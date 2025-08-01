# SP1 zkVM Performance Comparison: `no_std` vs `std`

A performance benchmarking project comparing standard library (`std`) and no-standard library (`no_std`) implementations in the SP1 zero-knowledge virtual machine (zkVM).

## Overview

This project demonstrates the performance differences between using Rust's standard library versus `no_std` alternatives when building zero-knowledge proofs with SP1. The comparison focuses on a realistic account management simulation that would be common in Solana Virtual Machine (SVM) operations.

## Project Structure

```
zkvm-perf/
├── so-std/          # Standard library implementation
├── not-std/         # no_std implementation  
├── runner/          # Performance benchmarking runner
├── build.sh         # Build script for all components
└── README.md        # This file
```

## Key Components

### `so-std/` - Standard Library Implementation
- Uses `std::collections::HashMap` and `std::vec::Vec`
- Full standard library support
- Heap-allocated data structures

### `not-std/` - No Standard Library Implementation  
- Uses `heapless::FnvIndexMap` and `heapless::Vec`
- `#![no_std]` attribute for minimal runtime
- Stack-allocated, fixed-size collections

### `runner/` - Performance Benchmarking Tool
- Executes both implementations with identical inputs
- Measures execution time and cycle count
- Compares performance metrics and calculates improvements

## Performance Results

Based on our benchmarking tests:

### Test Results Summary

| Input Size | Metric | std | no_std | Improvement |
|------------|--------|-----|--------|-------------|
| n=5 | Execution Time | 25.8ms | 17.5ms | **32.13% faster** |
| n=5 | Cycle Count | 17,901 | 7,095 | **60.37% reduction** |
| n=10 | Execution Time | 26.5ms | 17.7ms | **33.06% faster** |
| n=10 | Cycle Count | 22,218 | 7,510 | **66.20% reduction** |

### Key Findings

- **Consistent 60-66% cycle count reduction** with `no_std`
- **32-33% faster execution times** 
- Performance benefits scale well with increased workload
- Significant potential for reduced proof generation costs

## Getting Started

### Prerequisites

- Rust toolchain with SP1 support
- SP1 CLI tools installed
- `cargo prove` command available

### Installation

1. Clone the repository:
```bash
git clone <repository-url>
cd zkvm-perf
```

2. Build all components:
```bash
./build.sh
```

Or build individually:
```bash
# Build the zkVM programs
cd so-std && cargo prove build
cd ../not-std && cargo prove build

# Build the runner
cd ../runner && cargo build
```

### Running the Benchmark

Execute the performance comparison:

```bash
cd runner
cargo run
```

This will:
1. Set up proving keys for both implementations
2. Execute both programs with test inputs
3. Compare execution times and cycle counts
4. Display performance improvements

## Technical Details

### Account Management Simulation

Both implementations perform identical operations:
- Create account balance mappings
- Process transactions and update balances  
- Log all transactions
- Calculate total balance across all accounts
- Output results for verification

### Implementation Differences

| Aspect | std Implementation | no_std Implementation |
|--------|-------------------|----------------------|
| Collections | `HashMap`, `Vec` | `FnvIndexMap`, `heapless::Vec` |
| Memory | Heap allocated | Stack allocated |
| Size Limits | Dynamic growth | Fixed capacity (1024) |
| Runtime | Full std library | Minimal runtime |

### Why `no_std` Performs Better

1. **No Heap Allocation**: Eliminates malloc/free overhead
2. **Reduced Runtime**: Smaller, simpler execution environment  
3. **Fixed Memory Layout**: More predictable memory access patterns
4. **Less Abstraction**: Direct hardware-level operations

## Dependencies

### Core Dependencies
- `sp1-zkvm`: SP1 zero-knowledge virtual machine runtime
- `sp1-sdk`: SP1 software development kit for proving and verification

### `no_std` Specific Dependencies  
- `heapless`: Collections that don't require allocation
- `serde`: Serialization framework (with `no_std` support)

## Build Configuration

The project uses Cargo workspaces with specific configurations:

- **Release Profile**: Optimized builds with `panic = "abort"`
- **SP1 Integration**: Automatic ELF compilation for zkVM execution
- **Workspace Structure**: Shared dependencies and build configuration

## Use Cases

This benchmark is relevant for:

- **Blockchain Applications**: Optimizing transaction processing
- **Zero-Knowledge Proofs**: Reducing proof generation costs
- **Resource-Constrained Environments**: Embedded or edge computing
- **Performance-Critical Applications**: Where every cycle counts

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests if applicable
5. Submit a pull request

## License

[Add your license information here]

## Acknowledgments

- Built with [SP1 zkVM](https://github.com/succinctlabs/sp1) by Succinct Labs
- Uses the [heapless](https://github.com/japaric/heapless) crate for `no_std` collections