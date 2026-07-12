use std::os::unix::net::UnixStream;

use authgate_protocol::dbus::AuthgateProxy;
use authgate_protocol::{CameraState, EnrollmentState, Readiness};
use zbus::connection;

use crate::dbus::{BUS_NAME, OBJECT_PATH};
use crate::service::{AuthgateService, PROTOCOL_VERSION};

#[test]
fn service_exposes_versioned_redacted_status_directly() {
    let service = AuthgateService::default();

    assert_eq!(service.get_protocol_version(), PROTOCOL_VERSION);

    let status = service.get_status();
    assert_eq!(status.daemon.state, Readiness::Ready);
    assert_eq!(status.runtime.state, Readiness::Missing);
    assert_eq!(status.camera.state, CameraState::Unconfigured);
    assert_eq!(status.enrollment.state, EnrollmentState::Missing);

    let debug = format!("{status:?}").to_lowercase();
    for forbidden in [
        "frame",
        "embedding",
        "secret",
        "raw_score",
        "plaintext",
        "key",
    ] {
        assert!(!debug.contains(forbidden));
    }
}

#[test]
fn private_dbus_peer_round_trips_protocol_version_and_status() {
    zbus::block_on(async {
        let (server_stream, client_stream) = UnixStream::pair().unwrap();
        let guid = zbus::Guid::generate();
        let server_builder = connection::Builder::unix_stream(server_stream)
            .server(guid)
            .unwrap()
            .p2p()
            .serve_at(OBJECT_PATH, AuthgateService::default())
            .unwrap();
        let server_thread = std::thread::spawn(move || zbus::block_on(server_builder.build()));
        let client = connection::Builder::unix_stream(client_stream)
            .p2p()
            .build()
            .await
            .unwrap();
        let server = server_thread.join().unwrap().unwrap();

        let proxy = AuthgateProxy::builder(&client)
            .destination(BUS_NAME)
            .unwrap()
            .path(OBJECT_PATH)
            .unwrap()
            .build()
            .await
            .unwrap();

        assert_eq!(
            proxy.get_protocol_version().await.unwrap(),
            PROTOCOL_VERSION
        );
        let status = proxy.get_status().await.unwrap();
        assert_eq!(status.daemon.state, Readiness::Ready);
        assert_eq!(status.camera.state, CameraState::Unconfigured);
        assert!(status.pam_services.iter().all(|service| !service.enabled));

        drop(proxy);
        drop(client);
        drop(server);
    });
}
