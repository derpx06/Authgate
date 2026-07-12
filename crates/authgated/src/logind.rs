use zbus::fdo::DBusProxy;
use zbus::names::BusName;
use zbus::zvariant::OwnedObjectPath;
use zbus::Connection;

use crate::caller::{
    CallerFactsSource, PeerFacts, ResolveError, ResolvedCaller, SessionClass, SessionFacts,
};

const LOGIN1_SERVICE: &str = "org.freedesktop.login1";
const LOGIN1_MANAGER_PATH: &str = "/org/freedesktop/login1";

#[zbus::proxy(
    interface = "org.freedesktop.login1.Manager",
    default_service = "org.freedesktop.login1",
    default_path = "/org/freedesktop/login1"
)]
trait LoginManager {
    #[zbus(name = "GetSessionByPID")]
    fn get_session_by_pid(&self, pid: u32) -> zbus::Result<OwnedObjectPath>;
}

#[zbus::proxy(interface = "org.freedesktop.login1.Session")]
trait LoginSession {
    #[zbus(property)]
    fn id(&self) -> zbus::Result<String>;

    #[zbus(property)]
    fn user(&self) -> zbus::Result<(u32, OwnedObjectPath)>;

    #[zbus(property)]
    fn seat(&self) -> zbus::Result<(String, OwnedObjectPath)>;

    #[zbus(property, name = "Class")]
    fn session_class(&self) -> zbus::Result<String>;

    #[zbus(property)]
    fn active(&self) -> zbus::Result<bool>;

    #[zbus(property)]
    fn remote(&self) -> zbus::Result<bool>;
}

#[derive(Debug, Clone, Copy)]
pub struct ZbusCallerFacts<'a> {
    connection: &'a Connection,
}

impl<'a> ZbusCallerFacts<'a> {
    pub fn new(connection: &'a Connection) -> Self {
        Self { connection }
    }
}

impl CallerFactsSource for ZbusCallerFacts<'_> {
    async fn peer_facts(&self, unique_name: &str) -> Result<PeerFacts, ResolveError> {
        let bus_name =
            BusName::try_from(unique_name).map_err(|_| ResolveError::PeerCredentialsUnavailable)?;
        let proxy = DBusProxy::new(self.connection)
            .await
            .map_err(|_| ResolveError::PeerCredentialsUnavailable)?;
        let uid = proxy
            .get_connection_unix_user(bus_name.clone())
            .await
            .map_err(|_| ResolveError::PeerCredentialsUnavailable)?;
        let pid = proxy
            .get_connection_unix_process_id(bus_name)
            .await
            .map_err(|_| ResolveError::PeerCredentialsUnavailable)?;

        Ok(PeerFacts { uid, pid })
    }

    async fn session_facts(&self, pid: u32) -> Result<SessionFacts, ResolveError> {
        let manager = LoginManagerProxy::builder(self.connection)
            .destination(LOGIN1_SERVICE)
            .map_err(|_| ResolveError::SessionUnavailable)?
            .path(LOGIN1_MANAGER_PATH)
            .map_err(|_| ResolveError::SessionUnavailable)?
            .build()
            .await
            .map_err(|_| ResolveError::SessionUnavailable)?;
        let session_path = manager
            .get_session_by_pid(pid)
            .await
            .map_err(|_| ResolveError::SessionUnavailable)?;
        let session = LoginSessionProxy::builder(self.connection)
            .destination(LOGIN1_SERVICE)
            .map_err(|_| ResolveError::SessionUnavailable)?
            .path(session_path)
            .map_err(|_| ResolveError::SessionUnavailable)?
            .build()
            .await
            .map_err(|_| ResolveError::SessionUnavailable)?;

        let id = session
            .id()
            .await
            .map_err(|_| ResolveError::SessionUnavailable)?;
        let (uid, _) = session
            .user()
            .await
            .map_err(|_| ResolveError::SessionUnavailable)?;
        let (seat_id, _) = session
            .seat()
            .await
            .map_err(|_| ResolveError::SessionUnavailable)?;
        let class = session
            .session_class()
            .await
            .map_err(|_| ResolveError::SessionUnavailable)?;
        let active = session
            .active()
            .await
            .map_err(|_| ResolveError::SessionUnavailable)?;
        let remote = session
            .remote()
            .await
            .map_err(|_| ResolveError::SessionUnavailable)?;

        Ok(SessionFacts {
            id,
            uid,
            seat_id,
            class: SessionClass::from_logind(&class),
            active,
            remote,
        })
    }
}

pub async fn resolve_message_caller(
    connection: &Connection,
    header: &zbus::message::Header<'_>,
) -> Result<ResolvedCaller, ResolveError> {
    let source = ZbusCallerFacts::new(connection);
    resolve_caller(header.sender().map(|sender| sender.as_str()), &source).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::caller::CallerFactsSource;

    #[test]
    #[ignore = "requires AUTHGATE_TEST_SESSION_PID for an active local logind session"]
    fn live_system_bus_and_logind_read_active_session() {
        zbus::block_on(async {
            let pid = std::env::var("AUTHGATE_TEST_SESSION_PID")
                .expect("set AUTHGATE_TEST_SESSION_PID to a process in the active local session")
                .parse::<u32>()
                .unwrap();
            let connection = Connection::system().await.unwrap();
            let unique_name = connection.unique_name().unwrap().as_str();
            let source = ZbusCallerFacts::new(&connection);
            let peer = source.peer_facts(unique_name).await.unwrap();
            let session = source.session_facts(pid).await.unwrap();

            assert!(peer.pid > 0);
            assert_eq!(session.uid, peer.uid);
            assert_eq!(session.class, SessionClass::User);
            assert!(session.active);
            assert!(!session.remote);
            assert!(!session.seat_id.is_empty());
        });
    }
}

use crate::caller::resolve_caller;
