use sp1_sdk::{ProverClient, SP1Stdin, utils::setup_logger};
use std::fs;
use std::path::Path;
use std::time::Instant;

const ELF_PATH: &str = "../target/elf-compilation/riscv32im-succinct-zkvm-elf/release/guest-merkle-verifier";

/// Converts a hex string to a byte array
/// Returns an error if the hex string is invalid
fn hex_to_bytes(hex: &str) -> Result<Vec<u8>, String> {
    let hex = hex.trim_start_matches("0x");

    if hex.len() % 2 != 0 {
        return Err(format!("Hex string must have even length, got {}", hex.len()));
    }

    (0..hex.len())
        .step_by(2)
        .map(|i| {
            u8::from_str_radix(&hex[i..i + 2], 16)
                .map_err(|e| format!("Invalid hex at position {}: {}", i, e))
        })
        .collect()
}

/// Host program for SP1 Merkle proof verification
///
/// This program demonstrates how to use SP1 to generate zero-knowledge proofs
/// for Merkle tree verification. It:
/// 1. Sets up example Merkle proof inputs
/// 2. Passes them to the guest program running in the zkVM
/// 3. Generates a zero-knowledge proof of correct execution
/// 4. Verifies the proof and extracts the result
fn main() {
    // Set up logging
    setup_logger();

    println!("=== SP1 Merkle Proof Verification Demo ===\n");

    // Example Merkle proof
    // This example proves that leaf value 0x09 is part of a Merkle tree
    // with root 0xe74ae221cf067dc8e88195f5b30bfda60dc224a8cd5554bc6345c87ad8c6f925
    //
    // Tree structure (values in hex):
    //                    root
    //                   /    \
    //              hash1      sibling3
    //             /     \
    //        hash2      sibling2
    //       /     \
    //   sibling1  leaf(09)
    //   (04)

    let root_hex = "e74ae221cf067dc8e88195f5b30bfda60dc224a8cd5554bc6345c87ad8c6f925";
    let root_bytes = hex_to_bytes(root_hex).expect("Invalid root hex");
    let mut root = [0u8; 32];
    root.copy_from_slice(&root_bytes);

    let leaf_hex = "0000000000000000000000000000000000000000000000000000000000000009";
    let leaf_bytes = hex_to_bytes(leaf_hex).expect("Invalid leaf hex");
    let mut leaf = [0u8; 32];
    leaf.copy_from_slice(&leaf_bytes);

    // Build the proof path from leaf to root
    // Each tuple contains (sibling_hash, is_right_sibling)
    let sibling1_hex = "0000000000000000000000000000000000000000000000000000000000000004";
    let sibling1_bytes = hex_to_bytes(sibling1_hex).expect("Invalid sibling1 hex");
    let mut sibling1 = [0u8; 32];
    sibling1.copy_from_slice(&sibling1_bytes);

    let sibling2_hex = "deb2a27a00dbc46e3a59096a8d07d2b97f950158886411ff6a9c9ab9623dada6";
    let sibling2_bytes = hex_to_bytes(sibling2_hex).expect("Invalid sibling2 hex");
    let mut sibling2 = [0u8; 32];
    sibling2.copy_from_slice(&sibling2_bytes);

    let sibling3_hex = "2f4d3e941b602c50347af3f5c809a28737c27c7ce460e77b10739875ef957aa7";
    let sibling3_bytes = hex_to_bytes(sibling3_hex).expect("Invalid sibling3 hex");
    let mut sibling3 = [0u8; 32];
    sibling3.copy_from_slice(&sibling3_bytes);

    let proof = vec![
        (sibling1, false), // Sibling is on the left
        (sibling2, true),  // Sibling is on the right
        (sibling3, false), // Sibling is on the left
    ];

    println!("Merkle Proof Configuration:");
    println!("  Root:  {}", root_hex);
    println!("  Leaf:  {}", leaf_hex);
    println!("  Proof depth: {} levels\n", proof.len());
    
    // Check if the ELF file exists
    if !Path::new(ELF_PATH).exists() {
        panic!("ELF file not found at {}. Make sure to build the guest program first with 'cargo prove build --release -p guest-merkle-verifier'", ELF_PATH);
    }
    
    // Read the ELF file
    let elf = fs::read(ELF_PATH).expect("Failed to read ELF file");
    
    // Initialize the prover client
    let client = ProverClient::from_env();
    
    // Create stdin for the guest program
    let mut stdin = SP1Stdin::new();
    
    // Write the inputs to stdin
    stdin.write(&root);
    stdin.write(&leaf);
    stdin.write(&proof);
    
    println!("Generating proof...");
    let start_time = Instant::now();
    
    // Generate a proof
    let setup_result = client.setup(&elf);
    let pk = setup_result.0;
    let vk = setup_result.1;
    
    let prove_result = client.prove(&pk, &stdin).run().expect("Failed to generate proof");
    
    let elapsed = start_time.elapsed();
    println!("Proof generation completed in {:.2?}", elapsed);
    
    // Verify the proof
    println!("Verifying proof...");
    let start_time = Instant::now();
    
    client.verify(&prove_result, &vk).expect("Failed to verify proof");
    
    let elapsed = start_time.elapsed();
    println!("Proof verification completed in {:.2?}", elapsed);
    
    // Extract the result from public values
    let result: bool = prove_result.public_values.read();

    println!("\n=== Results ===");
    println!("Proof verification successful!");
    println!("Merkle proof is valid: {}", result);

    if result {
        println!("\n✓ Successfully proved that leaf {} is in the Merkle tree!", leaf_hex);
    } else {
        println!("\n✗ Failed to prove leaf is in the Merkle tree");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hex_to_bytes_valid() {
        let hex = "deadbeef";
        let result = hex_to_bytes(hex).unwrap();
        assert_eq!(result, vec![0xde, 0xad, 0xbe, 0xef]);
    }

    #[test]
    fn test_hex_to_bytes_with_0x_prefix() {
        let hex = "0xdeadbeef";
        let result = hex_to_bytes(hex).unwrap();
        assert_eq!(result, vec![0xde, 0xad, 0xbe, 0xef]);
    }

    #[test]
    fn test_hex_to_bytes_odd_length() {
        let hex = "abc";
        let result = hex_to_bytes(hex);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("even length"));
    }

    #[test]
    fn test_hex_to_bytes_invalid_chars() {
        let hex = "ghij";
        let result = hex_to_bytes(hex);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Invalid hex"));
    }

    #[test]
    fn test_hex_to_bytes_32_bytes() {
        let hex = "e74ae221cf067dc8e88195f5b30bfda60dc224a8cd5554bc6345c87ad8c6f925";
        let result = hex_to_bytes(hex).unwrap();
        assert_eq!(result.len(), 32);
    }
} 