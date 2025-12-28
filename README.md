# SP1 Merkle Tree Verification

This repository demonstrates how to implement and verify Merkle tree proofs using SP1 zero-knowledge proofs.

## Overview

The project showcases:
1. A guest program that verifies Merkle proofs inside the SP1 zkVM
2. A host program that sets up inputs, generates proofs, and verifies them

## Project Structure

```
sp1-merkle-proof/
├── guest-merkle-verifier/    # Guest program that runs in zkVM
│   ├── Cargo.toml
│   └── src/
│       └── main.rs           # Merkle verification logic
├── host/                     # Host program
│   ├── Cargo.toml
│   └── src/
│       └── main.rs           # Proof generation and verification
└── Cargo.toml                # Workspace configuration
```

## Prerequisites

**Important:** SP1 installation is required to build and run this project.

1. Install Rust: https://rustup.rs/
2. Install SP1 toolchain:
   ```bash
   curl -sSL https://sp1.succinct.xyz/install | bash
   ```
3. Add SP1 to your PATH:
   ```bash
   export PATH="$HOME/.sp1/bin:$PATH"
   ```
4. Verify installation:
   ```bash
   cargo prove --version
   ```

If `cargo prove` is not found, the SP1 toolchain is not properly installed and the project will not build.

## Build and Run

### 1. Build the Guest Program

```bash
cargo prove build --release -p guest-merkle-verifier
```

This will compile the guest program and generate the ELF file required by the zkVM.

### 2. Run the Host Program

```bash
cargo run --release -p host
```

This will:
- Read the guest program ELF
- Set up the example Merkle proof inputs
- Generate a zero-knowledge proof
- Verify the proof

## How It Works

### Guest Program

The guest program:
1. Reads the Merkle root, leaf, and proof from the host
2. Verifies the proof by recalculating the root hash
3. Commits the result (true/false) back to the host

### Host Program

The host program:
1. Sets up inputs (root, leaf, and proof)
2. Passes them to the guest program
3. Generates a zero-knowledge proof that the guest executed correctly
4. Verifies the proof
5. Extracts the result from the public values

## Customizing

To use your own Merkle tree:
1. Modify the host program to use your own Merkle root, leaf, and proof
2. The guest program should work with any valid Merkle proof using Keccak-256

## Features

- **Robust Error Handling**: Comprehensive validation of hex inputs with clear error messages
- **Detailed Documentation**: Inline comments explaining the Merkle verification algorithm
- **Visual Tree Representation**: Example includes a diagram showing the Merkle tree structure
- **Test Suite**: Unit tests for hex conversion and validation functions
- **Performance Metrics**: Timing information for proof generation and verification

## Code Quality

The implementation includes:

- Proper error handling with Result types
- Comprehensive inline documentation
- Example Merkle tree structure visualization
- Input validation for all hex strings
- Clear separation between host and guest programs
- Unit tests for utility functions

## Advanced Usage

- For larger Merkle trees, you may need to optimize the guest program
- SP1 provides precompiles for common cryptographic operations that can accelerate proof generation
- For production use, consider using the SP1 Prover Network instead of generating proofs locally

## Troubleshooting

### Build Errors

If you encounter build errors like "no such command: prove":
- Ensure SP1 is installed: `curl -sSL https://sp1.succinct.xyz/install | bash`
- Add SP1 to PATH: `export PATH="$HOME/.sp1/bin:$PATH"`
- Verify with: `cargo prove --version`

### Network Errors During Build

If the build fails downloading verification keys:
- Check your internet connection
- Try building again (the download may have been interrupted)
- Ensure you have sufficient disk space

## Resources

- [SP1 Documentation](https://docs.succinct.xyz/docs/sp1/introduction)
- [Merkle Tree Implementation Guide](https://medium.com/@VitalikButerin/optimistic-rollup-a-simple-revert-based-approach-a33737b726e3) 