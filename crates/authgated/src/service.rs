use authgate_protocol::SystemStatus;

pub use authgate_protocol::dbus::PROTOCOL_VERSION;

use crate::dbus::AuthgateDaemon;

#[derive(Debug, Default)]
pub struct AuthgateService {
    daemon: AuthgateDaemon,
}

impl AuthgateService {
    pub fn new(daemon: AuthgateDaemon) -> Self {
        Self { daemon }
    }
}

#[zbus::interface(name = "org.authgate.Authgate1")]
impl AuthgateService {
    pub fn get_protocol_version(&self) -> u32 {
        PROTOCOL_VERSION
    }

    pub fn get_status(&self) -> SystemStatus {
        self.daemon.status()
    }
}
