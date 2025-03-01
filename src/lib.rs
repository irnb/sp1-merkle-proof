// This is a workspace root crate
// It doesn't contain any functionality itself
// The actual code is in the guest-merkle-verifier and host crates

pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
} 