//! Vision runtime boundary scaffold for Authgate.
//!
//! This crate will validate signed model-pack manifests and run local detector,
//! liveness, quality, alignment, and embedding observations for `authgated`.
//! It must not decide PAM authorization or expose raw frames/embeddings.

#[cfg(test)]
mod tests {
    #[test]
    fn scaffold_vision_crate_is_available() {
        assert_eq!("authgate-vision", env!("CARGO_PKG_NAME"));
    }
}
