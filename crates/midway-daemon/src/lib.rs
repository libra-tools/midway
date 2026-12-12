//! Local daemon transport, peer authentication, and request dispatch.

pub mod server;
pub mod transport;

pub use server::{
    DaemonClient, DaemonReply, DaemonRequest, DispatchDecision, LifecycleHook,
    MAX_PROTOCOL_VERSION, MIN_PROTOCOL_VERSION, RequestLog, ServeOptions, ServerError,
    ServerHandle, ServerView, SessionIo, ShutdownWatch, SubscribeHandler, WORKER_SLOTS,
    dispatch_request, serve,
};
