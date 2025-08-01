use sp1_sdk::{ProverClient, SP1Stdin, SP1ProvingKey, SP1VerifyingKey};
use std::time::Instant;

// Include the ELF binaries from the built projects
const STD_ELF: &[u8] = include_bytes!("../../target/elf-compilation/riscv32im-succinct-zkvm-elf/release/so-std");
const NOSTD_ELF: &[u8] = include_bytes!("../../target/elf-compilation/riscv32im-succinct-zkvm-elf/release/not-std");

fn main() {
    let client = ProverClient::new();

    println!("=== SP1 no_std vs std Performance Test ===\n");

    // Setup proving keys
    println!("Setting up proving keys...");
    let (std_pk, _std_vk): (SP1ProvingKey, SP1VerifyingKey) = client.setup(STD_ELF);
    let (nostd_pk, _nostd_vk): (SP1ProvingKey, SP1VerifyingKey) = client.setup(NOSTD_ELF);

    // Test with different input sizes (reduced for faster testing)
    let test_sizes = [5, 10];

    for &n in &test_sizes {
        println!("Testing with n = {}", n);

        // Test std version
        let mut stdin = SP1Stdin::new();
        stdin.write(&n);

        println!("  Running std version...");
        let start = Instant::now();
        let (std_output, std_report) = client.execute(STD_ELF, stdin.clone()).run().unwrap();
        let std_execute_time = start.elapsed();

        // Test no_std version
        println!("  Running no_std version...");
        let start = Instant::now();
        let (nostd_output, nostd_report) = client.execute(NOSTD_ELF, stdin.clone()).run().unwrap();
        let nostd_execute_time = start.elapsed();

        // Skip proof generation for faster results - just show execution metrics
        println!("  (Skipping proof generation for faster results)");

        // Verify outputs are identical
        assert_eq!(
            std_output.as_slice(),
            nostd_output.as_slice(),
            "Outputs should be identical"
        );

        // Compare execution metrics
        println!("  Results:");
        println!("    std execution: {:?}", std_execute_time);
        println!("    no_std execution: {:?}", nostd_execute_time);
        println!("    std cycles: {}", std_report.total_instruction_count());
        println!(
            "    no_std cycles: {}",
            nostd_report.total_instruction_count()
        );

        let cycle_improvement = (std_report.total_instruction_count() as f64
            - nostd_report.total_instruction_count() as f64)
            / std_report.total_instruction_count() as f64
            * 100.0;
        let execution_time_improvement = (std_execute_time.as_nanos() as f64
            - nostd_execute_time.as_nanos() as f64)
            / std_execute_time.as_nanos() as f64
            * 100.0;

        println!("    Improvements:");
        println!("      Cycle reduction: {:.2}%", cycle_improvement);
        println!("      Execution time reduction: {:.2}%", execution_time_improvement);
        println!();
    }
}
