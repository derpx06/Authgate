use std::sync::Arc;

use authgated::dbus::{BUS_NAME, OBJECT_PATH};
use authgated::lifecycle::run_lifecycle_monitors;
use authgated::service::AuthgateService;
use authgated::transaction_registry::TransactionRegistry;
use authgated::{dbus::AuthgateDaemon, FakeHealthProvider};

fn main() -> zbus::Result<()> {
    zbus::block_on(async {
        let transaction_registry = Arc::new(TransactionRegistry::default());
        let daemon = AuthgateDaemon::with_transaction_registry(
            FakeHealthProvider,
            Arc::clone(&transaction_registry),
        );
        let connection = zbus::connection::Builder::system()?
            .name(BUS_NAME)?
            .serve_at(OBJECT_PATH, AuthgateService::new(daemon))?
            .build()
            .await?;

        run_lifecycle_monitors(connection, transaction_registry).await
    })
}
