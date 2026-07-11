//! Camera boundary scaffold for Authgate.
//!
//! This crate will own V4L2 discovery, persistent camera identity resolution,
//! exclusive leases, and daemon-scoped previews. It must not authenticate users
//! or auto-switch cameras during verification.

#[cfg(test)]
mod tests {
    #[test]
    fn scaffold_camera_crate_is_available() {
        assert_eq!("authgate-camera", env!("CARGO_PKG_NAME"));
    }
}
