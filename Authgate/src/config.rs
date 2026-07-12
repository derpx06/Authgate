pub const APP_ID: &str = "org.authgate.Authgate";
pub const RESOURCE_BASE_PATH: &str = "/org/authgate/Authgate";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const GETTEXT_PACKAGE: &str = "authgate";
pub const LOCALEDIR: &str = match option_env!("AUTHGATE_LOCALEDIR") {
    Some(value) => value,
    None => "/usr/share/locale",
};
pub const PKGDATADIR: &str = match option_env!("AUTHGATE_PKGDATADIR") {
    Some(value) => value,
    None => "/usr/share/authgate",
};
