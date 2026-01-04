use sp1_zkvm::io::{read, commit};
use tiny_keccak::{Hasher, Keccak};

/// Computes the Keccak-256 hash of the input data
///
/// # Arguments
/// * `data` - A byte slice to hash
///
/// # Returns
/// A 32-byte array containing the Keccak-256 hash
fn keccak256(data: &[u8]) -> [u8; 32] {
    let mut hasher = Keccak::v256();
    let mut output = [0u8; 32];
    hasher.update(data);
    hasher.finalize(&mut output);
    output
}

/// Guest program for verifying Merkle proofs inside the SP1 zkVM
///
/// This program:
/// 1. Reads a Merkle root, leaf value, and proof from the host
/// 2. Verifies the proof by recomputing the root from the leaf
/// 3. Commits the verification result (true/false) back to the host
///
/// The proof is a vector of (sibling_hash, is_right) tuples where:
/// - sibling_hash: The hash of the sibling node at this level
/// - is_right: true if the sibling is on the right, false if on the left
fn main() {
    // Read inputs from the host
    let root: [u8; 32] = read();  // Expected Merkle root
    let leaf: [u8; 32] = read();  // Leaf value to verify
    let proof: Vec<([u8; 32], bool)> = read();  // Proof path from leaf to root

    // Start with the leaf value and work our way up to the root
    let mut current = leaf;

    // Traverse the proof from leaf to root
    // At each level, combine the current hash with its sibling
    for (sibling, is_right) in proof {
        // Prepare a 64-byte buffer to hold both hashes
        let mut combined = [0u8; 64];

        if is_right {
            // Sibling is on the right: current || sibling
            combined[..32].copy_from_slice(&current);
            combined[32..].copy_from_slice(&sibling);
        } else {
            // Sibling is on the left: sibling || current
            combined[..32].copy_from_slice(&sibling);
            combined[32..].copy_from_slice(&current);
        }

        // Hash the combined values to get the parent node
        current = keccak256(&combined);
    }

    // After traversing the entire proof, check if we reached the expected root
    let is_valid = current == root;

    // Commit the result to the host's public values
    commit(&is_valid);
} 