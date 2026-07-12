/// D-Bus and logind observations for one prospective daemon caller.
///
/// Resolution is deliberately separate from authorization policy. No field in
/// this structure is trusted on its own: the bus UID must agree with logind,
/// and an operation must still enforce target UID, session, and seat policy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedCaller {
    pub unique_name: String,
    pub bus_uid: u32,
    pub pid: u32,
    pub session_id: String,
    pub session_uid: u32,
    pub seat_id: String,
    pub class: SessionClass,
    pub active: bool,
    pub remote: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PeerFacts {
    pub(crate) uid: u32,
    pub(crate) pid: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SessionFacts {
    pub(crate) id: String,
    pub(crate) uid: u32,
    pub(crate) seat_id: String,
    pub(crate) class: SessionClass,
    pub(crate) active: bool,
    pub(crate) remote: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResolveError {
    MissingSender,
    PeerCredentialsUnavailable,
    SessionUnavailable,
}

pub(crate) trait CallerFactsSource {
    async fn peer_facts(&self, unique_name: &str) -> Result<PeerFacts, ResolveError>;
    async fn session_facts(&self, pid: u32) -> Result<SessionFacts, ResolveError>;
}

pub(crate) async fn resolve_caller(
    unique_name: Option<&str>,
    source: &impl CallerFactsSource,
) -> Result<ResolvedCaller, ResolveError> {
    let unique_name = unique_name.ok_or(ResolveError::MissingSender)?;
    let peer = source.peer_facts(unique_name).await?;
    let session = source.session_facts(peer.pid).await?;

    Ok(ResolvedCaller {
        unique_name: unique_name.to_string(),
        bus_uid: peer.uid,
        pid: peer.pid,
        session_id: session.id,
        session_uid: session.uid,
        seat_id: session.seat_id,
        class: session.class,
        active: session.active,
        remote: session.remote,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionClass {
    User,
    Greeter,
    LockScreen,
    Background,
}

impl SessionClass {
    pub fn from_logind(value: &str) -> Self {
        match value {
            "user" => Self::User,
            "greeter" => Self::Greeter,
            "lock-screen" => Self::LockScreen,
            _ => Self::Background,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AuthorizedCaller {
    pub unique_name: String,
    pub uid: u32,
    pub pid: u32,
    pub session_id: String,
    pub seat_id: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallerRefusal {
    IdentityMismatch,
    WrongTargetUser,
    RemoteSession,
    InactiveSession,
    NoPhysicalSeat,
    UnsupportedSessionClass,
}

/// Authorizes an operation performed by a logged-in user for their own UID.
///
/// Greeter and lock-screen sessions require separate PAM-service policy and are
/// intentionally rejected by this self-service path. Callers must not expose
/// `CallerRefusal` details over public IPC; all variants map to a generic
/// refusal there.
pub fn authorize_self_service(
    caller: &ResolvedCaller,
    target_uid: u32,
) -> Result<AuthorizedCaller, CallerRefusal> {
    if caller.bus_uid != caller.session_uid {
        return Err(CallerRefusal::IdentityMismatch);
    }
    if caller.bus_uid != target_uid {
        return Err(CallerRefusal::WrongTargetUser);
    }
    if caller.remote {
        return Err(CallerRefusal::RemoteSession);
    }
    if !caller.active {
        return Err(CallerRefusal::InactiveSession);
    }
    if caller.seat_id.is_empty() {
        return Err(CallerRefusal::NoPhysicalSeat);
    }
    if caller.class != SessionClass::User {
        return Err(CallerRefusal::UnsupportedSessionClass);
    }

    Ok(AuthorizedCaller {
        unique_name: caller.unique_name.clone(),
        uid: caller.bus_uid,
        pid: caller.pid,
        session_id: caller.session_id.clone(),
        seat_id: caller.seat_id.clone(),
    })
}
