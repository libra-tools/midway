//! In-memory runtime. It does not open sockets, mount filesystems, or spawn processes.

use crate::contract::{CapabilityRequest, RuntimeCaps, RuntimeError, RuntimeStatus};

/// Fake runtime whose records live only in this process.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FakeRuntime {
    caps: RuntimeCaps,
    resources: u64,
    probes_started: u64,
}

impl FakeRuntime {
    /// Stores no records and starts no probes.
    pub const fn new(caps: RuntimeCaps) -> Self {
        Self {
            caps,
            resources: 0,
            probes_started: 0,
        }
    }

    /// Current counts. Both stay 0 until a later card stores a record.
    pub const fn status(&self) -> RuntimeStatus {
        RuntimeStatus {
            resources: self.resources,
            probes_started: self.probes_started,
        }
    }

    /// Accepts `request` only when its capability is declared.
    ///
    /// A missing capability returns [`RuntimeError::CapabilityUndeclared`] and
    /// leaves the resource count unchanged.
    pub const fn query(&self, request: CapabilityRequest) -> Result<(), RuntimeError> {
        if self.caps.contains(request.capability) {
            Ok(())
        } else {
            Err(RuntimeError::CapabilityUndeclared)
        }
    }
}
