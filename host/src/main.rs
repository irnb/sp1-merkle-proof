use sp1_sdk::{ProverClient, SP1Stdin, utils::setup_logger};
use std::fs;
use std::path::Path;
use std::time::Instant;

const ELF_PATH: &str = "../target/elf-compilation/riscv32im-succinct-zkvm-elf/release/guest-merkle-verifier";

/// Converts a hex string to a byte array
fn hex_to_bytes(hex: &str) -> Vec<u8> {
    let hex = hex.trim_start_matches("0x");
    (0..hex.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
        .collect()
}

fn main() {
    // Set up logging
    setup_logger();
    
    // Example Merkle proof
    // Root: Merkle tree root
    let root_hex = "e74ae221cf067dc8e88195f5b30bfda60dc224a8cd5554bc6345c87ad8c6f925";
    let root_bytes = hex_to_bytes(root_hex);
    let mut root = [0u8; 32];
    root.copy_from_slice(&root_bytes);
    
    // Leaf: The value we're proving is in the tree
    let leaf_hex = "0000000000000000000000000000000000000000000000000000000000000009";
    let leaf_bytes = hex_to_bytes(leaf_hex);
    let mut leaf = [0u8; 32];
    leaf.copy_from_slice(&leaf_bytes);
    
    // Proof: The path from leaf to root
    // Each element is a sibling hash and a boolean indicating if it's on the right
    let sibling1_hex = "0000000000000000000000000000000000000000000000000000000000000004";
    let sibling1_bytes = hex_to_bytes(sibling1_hex);
    let mut sibling1 = [0u8; 32];
    sibling1.copy_from_slice(&sibling1_bytes);
    
    let sibling2_hex = "deb2a27a00dbc46e3a59096a8d07d2b97f950158886411ff6a9c9ab9623dada6";
    let sibling2_bytes = hex_to_bytes(sibling2_hex);
    let mut sibling2 = [0u8; 32];
    sibling2.copy_from_slice(&sibling2_bytes);
    
    let sibling3_hex = "2f4d3e941b602c50347af3f5c809a28737c27c7ce460e77b10739875ef957aa7";
    let sibling3_bytes = hex_to_bytes(sibling3_hex);
    let mut sibling3 = [0u8; 32];
    sibling3.copy_from_slice(&sibling3_bytes);
    
    // Create the proof as a Vec of tuples (sibling_hash, is_right)
    let proof = vec![
        (sibling1, false), // false means sibling is on the left
        (sibling2, true),  // true means sibling is on the right
        (sibling3, false), // false means sibling is on the left
    ];
    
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
    let result = prove_result.public_values.raw() != "0x0000000000000000000000000000000000000000000000000000000000000000";
    
    println!("Proof verification result: {:?}", ());
    println!("Merkle proof is valid: {}", result);
} 