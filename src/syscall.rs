//! KNA-1 syscall table and version contract.
//!
//! Syscall numbers are stable and add-only. The x86_64 entry uses `syscall`
//! with the number in `rax`, arguments in `rdi, rsi, rdx, r10, r8, r9` and the
//! result in `rax`; the aarch64 backend will use `svc #0` with the number in
//! `x8`, arguments in `x0..x5` and the result in `x0`. Both return an `i64`
//! where non-negative values are success and negative values are
//! [`crate::KvError::as_status`] codes.

/// KNA-1 contract major version.
pub const KNA_VERSION_MAJOR: u16 = 1;
/// KNA-1 contract minor version.
pub const KNA_VERSION_MINOR: u16 = 0;

/// Syscall numbers (add-only).
pub mod nr {
    /// Query the ABI version and feature bits.
    pub const VERSION: u64 = 0;
    /// Terminate the calling task with a status.
    pub const EXIT: u64 = 1;
    /// Yield the CPU to another runnable task.
    pub const YIELD: u64 = 2;
    /// Return neutral information about the calling task.
    pub const TASK_SELF: u64 = 3;
    /// Spawn a task from an image with explicit handles.
    pub const TASK_SPAWN: u64 = 4;
    /// Close a handle.
    pub const HANDLE_CLOSE: u64 = 5;
    /// Duplicate a handle, optionally attenuating rights.
    pub const HANDLE_DUP: u64 = 6;
    /// Query object kind and rights of a handle.
    pub const HANDLE_INFO: u64 = 7;
    /// Create a VmObject of a given size.
    pub const VM_CREATE: u64 = 8;
    /// Map a VmObject or channel buffer into the address space.
    pub const VM_MAP: u64 = 9;
    /// Unmap a previously mapped range.
    pub const VM_UNMAP: u64 = 10;
    /// Change protection of a mapped range.
    pub const VM_PROTECT: u64 = 11;
    /// Read the monotonic clock.
    pub const TIME_MONOTONIC: u64 = 12;
    /// Read the realtime clock.
    pub const TIME_REALTIME: u64 = 13;
    /// Write bytes to the calling task's console handle.
    pub const CONSOLE_WRITE: u64 = 14;
    /// Create a bidirectional IPC channel pair.
    pub const CHANNEL_CREATE: u64 = 15;
    /// Send a message and optional handles over a channel.
    pub const CHANNEL_SEND: u64 = 16;
    /// Receive a message and optional handles from a channel.
    pub const CHANNEL_RECV: u64 = 17;
    /// Wait for events with a deadline.
    pub const EVENT_WAIT: u64 = 18;
    /// Open a path relative to a directory handle.
    pub const FS_OPEN: u64 = 19;
    /// Read from a file handle.
    pub const FS_READ: u64 = 20;
    /// Write to a file handle.
    pub const FS_WRITE: u64 = 21;
    /// Query file metadata.
    pub const FS_STAT: u64 = 22;
    /// Enumerate a directory handle.
    pub const FS_READDIR: u64 = 23;
    /// Create a timer handle.
    pub const TIMER_CREATE: u64 = 24;
    /// Arm or disarm a timer handle.
    pub const TIMER_SET: u64 = 25;
    /// First unassigned number; new calls start here.
    pub const NEXT: u64 = 26;
}

/// Feature bits reported by [`nr::VERSION`].
pub mod feature {
    /// Handles with explicit rights and generation.
    pub const HANDLES: u64 = 1 << 0;
    /// IPC channels with handle transfer.
    pub const IPC: u64 = 1 << 1;
    /// Event queues and deadline waits.
    pub const EVENT_QUEUE: u64 = 1 << 2;
    /// Handle-relative filesystem calls.
    pub const HANDLE_FS: u64 = 1 << 3;
    /// Typed timer handles.
    pub const TIMERS: u64 = 1 << 4;
    /// Async/batched network operations.
    pub const ASYNC_SOCKETS: u64 = 1 << 5;
    /// All features offered by KNA-1.0.
    pub const KNA1: u64 = HANDLES | IPC | EVENT_QUEUE | HANDLE_FS | TIMERS;
}

/// Version reply for [`nr::VERSION`].
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KnaVersion {
    pub abi_major: u16,
    pub abi_minor: u16,
    pub kernel_major: u16,
    pub kernel_minor: u16,
    pub features: u64,
}

impl KnaVersion {
    /// Version currently implemented by the kernel.
    pub const CURRENT: Self = Self {
        abi_major: KNA_VERSION_MAJOR,
        abi_minor: KNA_VERSION_MINOR,
        kernel_major: 0,
        kernel_minor: 1,
        features: feature::KNA1,
    };
}

/// Named description of a syscall number.
pub const fn name(number: u64) -> Option<&'static str> {
    Some(match number {
        nr::VERSION => "version",
        nr::EXIT => "exit",
        nr::YIELD => "yield",
        nr::TASK_SELF => "task_self",
        nr::TASK_SPAWN => "task_spawn",
        nr::HANDLE_CLOSE => "handle_close",
        nr::HANDLE_DUP => "handle_dup",
        nr::HANDLE_INFO => "handle_info",
        nr::VM_CREATE => "vm_create",
        nr::VM_MAP => "vm_map",
        nr::VM_UNMAP => "vm_unmap",
        nr::VM_PROTECT => "vm_protect",
        nr::TIME_MONOTONIC => "time_monotonic",
        nr::TIME_REALTIME => "time_realtime",
        nr::CONSOLE_WRITE => "console_write",
        nr::CHANNEL_CREATE => "channel_create",
        nr::CHANNEL_SEND => "channel_send",
        nr::CHANNEL_RECV => "channel_recv",
        nr::EVENT_WAIT => "event_wait",
        nr::FS_OPEN => "fs_open",
        nr::FS_READ => "fs_read",
        nr::FS_WRITE => "fs_write",
        nr::FS_STAT => "fs_stat",
        nr::FS_READDIR => "fs_readdir",
        nr::TIMER_CREATE => "timer_create",
        nr::TIMER_SET => "timer_set",
        _ => return None,
    })
}

/// Decoded raw syscall request.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SyscallRequest {
    pub number: u64,
    pub args: [u64; 6],
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn syscall_numbers_are_contiguous_and_named() {
        for number in 0..nr::NEXT {
            assert!(name(number).is_some(), "missing name for syscall {number}");
        }
        assert_eq!(name(nr::NEXT), None);
        assert_eq!(nr::NEXT, 26);
        assert_eq!(nr::VERSION, 0);
        assert_eq!(nr::TIMER_SET, nr::NEXT - 1);
    }

    #[test]
    fn version_contract_is_stable() {
        let version = KnaVersion::CURRENT;
        assert_eq!(version.abi_major, 1);
        assert_eq!(version.abi_minor, 0);
        assert_eq!(core::mem::size_of::<KnaVersion>(), 16);
        assert_eq!(core::mem::offset_of!(KnaVersion, features), 8);
        assert_eq!(version.features & feature::HANDLES, feature::HANDLES);
        assert_eq!(version.features & feature::IPC, feature::IPC);
        assert_eq!(feature::KNA1 & feature::ASYNC_SOCKETS, 0);
    }

    #[test]
    fn syscall_request_layout() {
        assert_eq!(core::mem::size_of::<SyscallRequest>(), 56);
        assert_eq!(core::mem::offset_of!(SyscallRequest, args), 8);
    }
}
