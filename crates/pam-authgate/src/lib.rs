//! PAM module ABI boundary scaffold.
//!
//! The future `pam_authgate.so` must remain a small bridge from PAM to one
//! bounded daemon verification transaction. It must not contain ML, camera,
//! template, vault, or PAM-file modification logic.

#[cfg(test)]
mod tests {
    #[test]
    fn scaffold_pam_crate_is_available() {
        assert_eq!("pam-authgate", env!("CARGO_PKG_NAME"));
    }
}
