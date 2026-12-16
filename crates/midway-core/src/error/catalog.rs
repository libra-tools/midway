//! Registered error codes and their process-level behavior.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum ErrorCategory {
    Core,
    Config,
    Cli,
    Ipc,
    Runtime,
    Bounds,
    Ledger,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ErrorCatalogEntry {
    pub code: &'static str,
    pub category: ErrorCategory,
    pub exit_code: u8,
    pub retryable: bool,
    pub description: &'static str,
}

// Generate the discriminants and their rows together so typed lookups are total.
macro_rules! error_catalog {
    ($( $name:ident, $code:literal, $category:ident, $exit:literal, $retry:literal, $description:literal; )+) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum ErrorCode { $( $name, )+ }

        pub static ERROR_CATALOG: &[ErrorCatalogEntry] = &[
            $( ErrorCatalogEntry {
                code: $code,
                category: ErrorCategory::$category,
                exit_code: $exit,
                retryable: $retry,
                description: $description,
            }, )+
        ];

        impl ErrorCode {
            pub fn entry(self) -> &'static ErrorCatalogEntry {
                &ERROR_CATALOG[self as usize]
            }
        }
    };
}

error_catalog! {
    Internal, "MW-CORE-001", Core, 1, false, "Internal failure";
    InvalidConfig, "MW-CFG-001", Config, 10, false, "Invalid configuration or schema";
    UnsafeConfigPath, "MW-CFG-002", Config, 10, false, "Unsafe configuration or invalid path length";
    InvalidArguments, "MW-CLI-001", Cli, 2, false, "Invalid CLI arguments or usage";
    UnsupportedProtocol, "MW-IPC-001", Ipc, 20, false, "Unsupported IPC protocol version";
    DaemonUnreachable, "MW-IPC-002", Ipc, 20, true, "Daemon unreachable or offline";
    FrameTooLarge, "MW-IPC-003", Ipc, 20, false, "IPC frame exceeds 1 MiB";
    MalformedFrame, "MW-IPC-004", Ipc, 20, false, "Invalid IPC frame, UTF-8, JSON, or schema";
    PeerDeniedOrConflict, "MW-IPC-005", Ipc, 20, false, "IPC peer authentication or permission denied, or instance conflict";
    NestingTooDeep, "MW-IPC-006", Ipc, 20, false, "IPC JSON nesting depth exceeds limit";
    CapabilityUndeclared, "MW-RT-001", Runtime, 30, false, "Requested runtime capability is not declared";
    NameConflict, "MW-RT-002", Runtime, 30, false, "Container name already exists";
    ContainerNotFound, "MW-RT-003", Runtime, 30, false, "Container does not exist";
    CancelledBeforeCommit, "MW-RT-004", Runtime, 30, false, "Cancelled before commit";
    OutputTooLarge, "MW-RT-005", Runtime, 30, false, "Exec stdout exceeds 65536 bytes";
    InvalidPty, "MW-RT-006", Runtime, 30, false, "PTY size is outside 1..=512 or the session does not exist";
    MountPathEscaped, "MW-RT-007", Runtime, 30, false, "Mount path escaped the allowed root";
    HostPortConflict, "MW-RT-008", Runtime, 30, false, "Host port is already bound in this project";
    InvalidHostPort, "MW-RT-009", Runtime, 30, false, "Host port must not be 0";
    InvalidOrDuplicateNetwork, "MW-RT-010", Runtime, 30, false, "Network name is empty or already reserved in this project";
    LogEntryTooLarge, "MW-RT-011", Runtime, 30, false, "Log entry exceeds 16384 bytes";
    UnknownRuntimeEvent, "MW-RT-012", Runtime, 30, false, "Runtime event name is outside the closed vocabulary";
    ArchiveBudgetExceeded, "MW-BND-001", Bounds, 40, false, "Archive entry count, size, or compression ratio exceeds budget";
    ArchivePathEscaped, "MW-BND-002", Bounds, 40, false, "Archive entry path or link target escaped destination";
    DocumentBudgetExceeded, "MW-BND-003", Bounds, 40, false, "Document exceeds byte or nesting depth budget";
    UnsupportedLedgerSchema, "MW-LED-001", Ledger, 50, false, "Unsupported resource ledger schema version";
    UnknownLedgerKind, "MW-LED-002", Ledger, 50, false, "Unknown observed resource kind for reconciliation";
}

pub fn lookup_error_code(code: &str) -> Option<&'static ErrorCatalogEntry> {
    ERROR_CATALOG.iter().find(|entry| entry.code == code)
}
