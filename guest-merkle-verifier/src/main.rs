use sp1_zkvm::io::{read, commit};
use tiny_keccak::{Hasher, Keccak};

// Compute keccak256 hash using the tiny-keccak crate
fn keccak256(data: &[u8]) -> [u8; 32] {
    let mut hasher = Keccak::v256();
    let mut output = [0u8; 32];
    hasher.update(data);
    hasher.finalize(&mut output);
    output
}

fn main() {
    // Read inputs from the host
    let root: [u8; 32] = read();
    let leaf: [u8; 32] = read();
    let proof: Vec<([u8; 32], bool)> = read();
    
    // Verify the Merkle proof
    let mut current = leaf;
    
    // Go through each level of the proof
    for (sibling, is_right) in proof {
        if is_right {
            // Current is the left node, sibling is the right node
            let mut combined = [0u8; 64];
            combined[..32].copy_from_slice(&current);
            combined[32..].copy_from_slice(&sibling);
            current = keccak256(&combined);
        } else {
            // Current is the right node, sibling is the left node
            let mut combined = [0u8; 64];
            combined[..32].copy_from_slice(&sibling);
            combined[32..].copy_from_slice(&current);
            current = keccak256(&combined);
        }
    }
    
    // Check if the calculated root matches the expected root
    let is_valid = current == root;
    
    // Commit the result to the host
    commit(&is_valid);
} 