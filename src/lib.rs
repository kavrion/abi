//! Kavrion Native ABI 1 (KNA-1) neutral contract.
//!
//! This crate is dependency-free and `no_std`. It defines the neutral
//! primitives shared by the trusted core, kernel services and ABI
//! personalities:
//!
//! - errors and status codes (`KvError`) with no Linux `errno` values;
//! - neutral scalar/time/credential types and open/xattr/mount flags;
//! - opaque handles with generation and explicit rights;
//! - ABI personality identifiers and capability masks;
//! - the KNA-1 syscall table, version descriptor, memory protection and IPC
//!   message contracts.
//!
//! Design rules:
//! - Add, never change: syscall numbers, error codes and `repr(C)` layouts are
//!   versioned ABI surface.
//! - No Linux errno, flags, struct names or semantics enter this crate; the
//!   optional `abi-linux` personality translates its own contract into these
//!   neutral primitives.
//! - `repr(C)` and `repr(transparent)` everywhere a type crosses the ABI
//!   boundary; tests assert sizes and offsets.
#![cfg_attr(not(test), no_std)]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod abi;
pub mod caps;
pub mod error;
pub mod flags;
pub mod handle;
pub mod identity;
pub mod ipc;
pub mod ipc_hub;
pub mod memory;
pub mod mount;
pub mod syscall;
pub mod time;
pub mod types;

pub use abi::{
    ABI_CAP_COEXISTENT, ABI_CAP_HANDLE_TRANSFER, ABI_CAP_LINUX_COMPAT, ABI_CAP_NATIVE,
    ABI_CAPABILITIES, AbiDescriptor, AbiId, AbiPersonality,
};
pub use error::{KvError, KvResult};
pub use flags::{AccessMode, OpenFlags};
pub use handle::{Handle, HandleInfo, ObjectKind, Rights};
pub use types::{
    ClockId, Dev, FileKind, FileMetadata, FsDirEntry, Gid, Ino, Mode, Off, PeerCredentials, Pid,
    Size, Timespec, Uid,
};
