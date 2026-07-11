//! Shared fake adapters for Authgate contract tests.
//!
//! This crate is reserved for deterministic test doubles used by daemon,
//! camera, vision, vault, helper, PAM, and GUI contract tests.

#[cfg(test)]
mod tests {
    #[test]
    fn scaffold_test_support_crate_is_available() {
        assert_eq!("authgate-test-support", env!("CARGO_PKG_NAME"));
    }
}
