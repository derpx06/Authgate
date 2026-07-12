use std::sync::Arc;

use futures_util::future::try_join3;
use futures_util::StreamExt;
use zbus::fdo::DBusProxy;
use zbus::zvariant::OwnedObjectPath;
use zbus::Connection;

use crate::transaction_registry::TransactionRegistry;

const LOGIN1_SERVICE: &str = "org.freedesktop.login1";
const LOGIN1_MANAGER_PATH: &str = "/org/freedesktop/login1";

#[zbus::proxy(
    interface = "org.freedesktop.login1.Manager",
    default_service = "org.freedesktop.login1",
    default_path = "/org/freedesktop/login1"
)]
trait LoginLifecycleManager {
    #[zbus(signal)]
    fn session_removed(&self, id: &str, object_path: OwnedObjectPath) -> zbus::Result<()>;

    #[zbus(signal)]
    fn seat_removed(&self, id: &str, object_path: OwnedObjectPath) -> zbus::Result<()>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LifecycleEvent {
    CallerDisconnected(String),
    SessionRemoved(String),
    SeatRemoved(String),
}

pub fn disconnected_unique_name<'a>(
    name: &'a str,
    old_owner: Option<&str>,
    new_owner: Option<&str>,
) -> Option<&'a str> {
    (name.starts_with(':') && old_owner == Some(name) && new_owner.is_none()).then_some(name)
}

pub fn apply_lifecycle_event(registry: &TransactionRegistry, event: LifecycleEvent) -> usize {
    match event {
        LifecycleEvent::CallerDisconnected(unique_name) => {
            registry.cancel_disconnected(&unique_name)
        }
        LifecycleEvent::SessionRemoved(session_id) => registry.cancel_session(&session_id),
        LifecycleEvent::SeatRemoved(seat_id) => registry.cancel_seat(&seat_id),
    }
}

/// Runs every safety-critical lifecycle subscription for the daemon.
///
/// This future deliberately never succeeds during normal service operation. If
/// a signal stream closes or a signal cannot be decoded, it returns an error so
/// the service process exits instead of continuing without cancellation
/// coverage.
pub async fn run_lifecycle_monitors(
    connection: Connection,
    registry: Arc<TransactionRegistry>,
) -> zbus::Result<()> {
    let name_monitor = monitor_caller_disconnects(connection.clone(), Arc::clone(&registry));
    let session_monitor = monitor_session_removals(connection.clone(), Arc::clone(&registry));
    let seat_monitor = monitor_seat_removals(connection, registry);

    try_join3(name_monitor, session_monitor, seat_monitor)
        .await
        .map(|_| ())
}

async fn monitor_caller_disconnects(
    connection: Connection,
    registry: Arc<TransactionRegistry>,
) -> zbus::Result<()> {
    let proxy = DBusProxy::new(&connection).await?;
    let mut signals = proxy.receive_name_owner_changed().await?;

    while let Some(signal) = signals.next().await {
        let args = signal.args()?;
        let name = args.name().as_str();
        let old_owner = args.old_owner().as_ref().map(|owner| owner.as_str());
        let new_owner = args.new_owner().as_ref().map(|owner| owner.as_str());
        if let Some(unique_name) = disconnected_unique_name(name, old_owner, new_owner) {
            apply_lifecycle_event(
                &registry,
                LifecycleEvent::CallerDisconnected(unique_name.to_string()),
            );
        }
    }

    Err(zbus::Error::Failure(
        "D-Bus caller lifecycle signal stream closed".to_string(),
    ))
}

async fn monitor_session_removals(
    connection: Connection,
    registry: Arc<TransactionRegistry>,
) -> zbus::Result<()> {
    let proxy = LoginLifecycleManagerProxy::builder(&connection)
        .destination(LOGIN1_SERVICE)?
        .path(LOGIN1_MANAGER_PATH)?
        .build()
        .await?;
    let mut signals = proxy.receive_session_removed().await?;

    while let Some(signal) = signals.next().await {
        let args = signal.args()?;
        apply_lifecycle_event(
            &registry,
            LifecycleEvent::SessionRemoved(args.id().to_string()),
        );
    }

    Err(zbus::Error::Failure(
        "logind session lifecycle signal stream closed".to_string(),
    ))
}

async fn monitor_seat_removals(
    connection: Connection,
    registry: Arc<TransactionRegistry>,
) -> zbus::Result<()> {
    let proxy = LoginLifecycleManagerProxy::builder(&connection)
        .destination(LOGIN1_SERVICE)?
        .path(LOGIN1_MANAGER_PATH)?
        .build()
        .await?;
    let mut signals = proxy.receive_seat_removed().await?;

    while let Some(signal) = signals.next().await {
        let args = signal.args()?;
        apply_lifecycle_event(
            &registry,
            LifecycleEvent::SeatRemoved(args.id().to_string()),
        );
    }

    Err(zbus::Error::Failure(
        "logind seat lifecycle signal stream closed".to_string(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "requires a live system bus and systemd-logind"]
    fn live_system_bus_allows_required_lifecycle_subscriptions() {
        zbus::block_on(async {
            let connection = Connection::system().await.unwrap();

            let bus = DBusProxy::new(&connection).await.unwrap();
            let _caller_disconnects = bus.receive_name_owner_changed().await.unwrap();

            let login = LoginLifecycleManagerProxy::builder(&connection)
                .destination(LOGIN1_SERVICE)
                .unwrap()
                .path(LOGIN1_MANAGER_PATH)
                .unwrap()
                .build()
                .await
                .unwrap();
            let _session_removals = login.receive_session_removed().await.unwrap();
            let _seat_removals = login.receive_seat_removed().await.unwrap();
        });
    }
}
