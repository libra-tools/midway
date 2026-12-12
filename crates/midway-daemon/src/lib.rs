//! Local daemon transport, peer authentication, request dispatch, and event broadcast.

pub mod events;
pub mod lifecycle;
pub mod server;
pub mod transport;

pub use events::{EVENT_RING_CAPACITY, EventBroker, EventFrame, PublishError};
pub use lifecycle::{InstanceRecord, StartId};
pub use server::{
    DaemonClient, DaemonReply, DaemonRequest, DispatchDecision, LifecycleHook,
    MAX_PROTOCOL_VERSION, MIN_PROTOCOL_VERSION, RequestLog, ServeOptions, ServerError,
    ServerHandle, ServerView, SessionIo, ShutdownWatch, SubscribeHandler, WORKER_SLOTS,
    dispatch_request, serve,
};
