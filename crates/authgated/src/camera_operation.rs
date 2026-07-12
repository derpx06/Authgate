use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// Process-local serialization for operations that may acquire a camera.
///
/// Acquiring this gate reserves the daemon's camera transaction slot. It does
/// not itself open a device; authorization and deadline checks still happen
/// before an adapter is allowed to acquire the camera.
#[derive(Debug, Clone, Default)]
pub(crate) struct CameraOperationGate {
    active: Arc<AtomicBool>,
}

impl CameraOperationGate {
    pub(crate) fn try_acquire(&self) -> Option<CameraOperationPermit> {
        self.active
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .ok()
            .map(|_| CameraOperationPermit {
                active: Arc::clone(&self.active),
            })
    }
}

#[derive(Debug)]
pub(crate) struct CameraOperationPermit {
    active: Arc<AtomicBool>,
}

impl Drop for CameraOperationPermit {
    fn drop(&mut self) {
        self.active.store(false, Ordering::SeqCst);
    }
}
