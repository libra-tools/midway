//! In-memory runtime contract. This crate does not touch a host container engine.

mod contract;
mod fake;

pub use contract::{
    CapabilityRequest, RuntimeCapability, RuntimeCaps, RuntimeError, RuntimeStatus,
};
pub use fake::FakeRuntime;
