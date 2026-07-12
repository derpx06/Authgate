use std::future::pending;

use authgated::dbus::{BUS_NAME, OBJECT_PATH};
use authgated::service::AuthgateService;

fn main() -> zbus::Result<()> {
    zbus::block_on(async {
        let _connection = zbus::connection::Builder::system()?
            .name(BUS_NAME)?
            .serve_at(OBJECT_PATH, AuthgateService::default())?
            .build()
            .await?;

        pending::<()>().await;
        Ok(())
    })
}
