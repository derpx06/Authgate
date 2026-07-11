//! Encrypted template vault boundary scaffold for Authgate.
//!
//! This crate will own versioned encrypted per-user template records and the
//! key-provider interface. It is the only planned boundary for plaintext
//! embeddings and must never expose them through public protocol types.

#[cfg(test)]
mod tests {
    #[test]
    fn scaffold_vault_crate_is_available() {
        assert_eq!("authgate-vault", env!("CARGO_PKG_NAME"));
    }
}
