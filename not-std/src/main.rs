#![no_std]

use heapless::{FnvIndexMap, Vec};

fn main() {
    // Read input
    let n: u32 = sp1_zkvm::io::read();

    // Simulate account management operations using no_std
    let mut accounts: FnvIndexMap<u32, u64, 1024> = FnvIndexMap::new();
    let mut transaction_log: Vec<(u32, u64), 1024> = Vec::new();

    // Perform operations that would be common in SVM
    for i in 0..n {
        // Account balance operations
        let balance = accounts.get(&i).unwrap_or(&0) + 1000;
        let _ = accounts.insert(i, balance);

        // Log transaction
        let _ = transaction_log.push((i, balance));

        // Some computation
        let _hash = simple_hash(balance);
    }

    // Verify all accounts processed
    let total_balance: u64 = accounts.values().sum();

    // Write result
    sp1_zkvm::io::commit(&(total_balance as u32));
    sp1_zkvm::io::commit(&(transaction_log.len() as u32));
}

fn simple_hash(value: u64) -> u64 {
    value.wrapping_mul(1103515245).wrapping_add(12345)
}
