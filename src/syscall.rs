//! KNA-1 syscall table and version contract.
//!
//! Syscall numbers are stable and add-only. The neutral x86_64 entry
//! convention passes the number in `rax`, arguments in `rdi, rsi, rdx, r10,
//! r8, r9` and the result in `rax`; the aarch64 backend will use `svc #0` with
//! the number in `x8`, arguments in `x0..x5` and the result in `x0`. The entry
//! layout is configurable in the core so an ABI personality adapter can install
//! its own register mapping and `FMASK`. Every call returns an `i64` where
//! non-negative values are success and negative values are
//! [`crate::KvError::as_status`] codes.
//!
//! Argument contracts (all pointers are validated against the caller's address
//! space and must be non-null when a non-zero length is passed):
//!
//! - `VERSION(out_version)` writes [`KnaVersion`] and returns 0.
//! - `EXIT(status)` terminates the calling task; `YIELD()` yields the CPU;
//!   `TASK_SELF()` returns the current pid.
//! - `HANDLE_CLOSE(handle)` releases a handle; `HANDLE_DUP(handle, rights, out_handle)`
//!   duplicates it with attenuated rights (`rights == 0` keeps the current
//!   rights); `HANDLE_INFO(handle, out_info)` writes [`crate::HandleInfo`].
//! - `TIME_MONOTONIC(out_timespec, 0)` and `TIME_REALTIME(out_timespec, 0)`
//!   write a [`crate::Timespec`] and return 0.
//! - `CONSOLE_WRITE(ptr, len, 0)` copies validated user bytes to the console
//!   and returns the byte count.
//! - `CHANNEL_CREATE(out_handles, limits_ptr_or_0, 0)` creates a bidirectional
//!   channel pair and writes two handles to `out_handles`; `limits_ptr_or_0`
//!   optionally points to [`crate::ipc::ChannelLimits`] and must be within the
//!   kernel's documented hard limits.
//! - `CHANNEL_SEND(handle, ptr, len, flags)` enqueues one bounded message and
//!   returns 0; `CHANNEL_RECV(handle, ptr, capacity, flags)` dequeues one
//!   message and returns its byte length. Both accept
//!   [`crate::ipc::ChannelFlags`] values and never allocate in the hot path.
//! - `EVENT_WAIT(handle, event_mask, deadline_ns, out_record)` waits for
//!   channel or timer readiness until `deadline_ns` (0 blocks, 1 means
//!   immediate poll) and writes [`crate::ipc::EventRecord`], returning 0;
//!   timeout returns `Timeout`. Timer expiry reports `EventMask::TIMER`.
//!   KNA-1.0 has no native wait queue: the kernel yields between readiness
//!   polls, so callers needing low latency should arm a timer deadline.
//! - `VM_CREATE(size, flags, out_handle)` validates `size` (page aligned,
//!   bounded by [`crate::memory::MAX_VM_OBJECT_SIZE`]) and `flags`
//!   ([`crate::memory::VmMapFlags`]) and writes a `VmObject` handle.
//!   `VM_MAP(handle, addr, len, prot, flags, out_mapping_or_0)` validates W^X
//!   [`crate::memory::VmProtection`], maps the requested range into the
//!   caller's address space (anonymous private/neutral mapping; `FIXED` places
//!   at `addr`, otherwise `addr` must be 0) and returns the mapped address; a
//!   non-zero `out_mapping_or_0` also receives an optional `Mapping` handle.
//!   `VM_UNMAP(addr, len)` and `VM_PROTECT(addr, len, prot)` accept only exact
//!   ranges previously created by `VM_MAP` for the caller and keep the
//!   W^X/attenuation policy of the backing VmObject. `SHARED`, `RESERVE` and
//!   `GUARD` are reserved and return `NotSupported` in KNA-1.0.
//! - `FS_OPEN(dir_handle, path_ptr, flags, mode, out_handle)` opens a path
//!   relative to `dir_handle` (`Handle::NULL` names the task's namespace root)
//!   using validated UTF-8 bytes of at most [`FS_PATH_MAX`] bytes and the
//!   neutral [`crate::OpenFlags`] subset accepted by [`validate_open_flags`].
//!   Only regular files and directories are represented as `File`/`Directory`
//!   handles (other inode kinds return `NotSupported`); `mode` carries
//!   permission bits. `FS_READ(handle, ptr, len, 0)`
//!   and `FS_WRITE(handle, ptr, len, 0)` move at most [`FS_IO_MAX`] bytes and
//!   return the byte count. `FS_STAT(handle, out_metadata, 0)` writes
//!   [`crate::types::FileMetadata`]. `FS_READDIR(handle, ptr, capacity, 0)`
//!   writes one `FsDirEntry` header followed by its UTF-8 name bytes and
//!   returns the record length, or 0 at end of directory.
//! - `TIMER_CREATE(out_handle, 0, 0)` creates a disarmed timer handle;
//!   `TIMER_SET(handle, spec_ptr, 0)` arms, rearms or disarms it from a
//!   validated [`crate::ipc::TimerSpec`] deadline/interval. Timers share state
//!   across duplicated handles and expire during `EVENT_WAIT`.
//!
//! `TASK_SPAWN` stays reserved and returns `NotSupported` in KNA-1.0: a safe
//! native spawn requires a validated native executable image, initial address
//! space construction and handle bootstrap that are not part of the neutral
//! service layer yet. It is not advertised in the implemented feature mask.

use crate::KvResult;
use crate::flags::OpenFlags;

/// KNA-1 contract major version.
pub const KNA_VERSION_MAJOR: u16 = 1;
/// KNA-1 contract minor version.
pub const KNA_VERSION_MINOR: u16 = 0;

/// Syscall numbers (add-only).
pub mod nr {
    /// Query the ABI version and feature bits: `VERSION(out_version_ptr)`.
    pub const VERSION: u64 = 0;
    /// Terminate the calling task with a status: `EXIT(status)`.
    pub const EXIT: u64 = 1;
    /// Yield the CPU to another runnable task.
    pub const YIELD: u64 = 2;
    /// Return the calling task's pid.
    pub const TASK_SELF: u64 = 3;
    /// Spawn a task from an image with explicit handles (reserved).
    pub const TASK_SPAWN: u64 = 4;
    /// Close a handle: `HANDLE_CLOSE(handle)`.
    pub const HANDLE_CLOSE: u64 = 5;
    /// Duplicate a handle: `HANDLE_DUP(handle, rights, out_handle_ptr)`.
    pub const HANDLE_DUP: u64 = 6;
    /// Query object kind and rights: `HANDLE_INFO(handle, out_info_ptr)`.
    pub const HANDLE_INFO: u64 = 7;
    /// Create a VmObject of a given size (reserved).
    pub const VM_CREATE: u64 = 8;
    /// Map a VmObject or channel buffer into the address space (reserved).
    pub const VM_MAP: u64 = 9;
    /// Unmap a previously mapped range (reserved).
    pub const VM_UNMAP: u64 = 10;
    /// Change protection of a mapped range (reserved).
    pub const VM_PROTECT: u64 = 11;
    /// Read the monotonic clock: `TIME_MONOTONIC(out_timespec_ptr, 0)`.
    pub const TIME_MONOTONIC: u64 = 12;
    /// Read the realtime clock: `TIME_REALTIME(out_timespec_ptr, 0)`.
    pub const TIME_REALTIME: u64 = 13;
    /// Write bytes to the calling task's console:
    /// `CONSOLE_WRITE(ptr, len, 0)`.
    pub const CONSOLE_WRITE: u64 = 14;
    /// Create a bidirectional IPC channel pair:
    /// `CHANNEL_CREATE(out_handles_ptr, limits_ptr_or_0, 0)`.
    pub const CHANNEL_CREATE: u64 = 15;
    /// Send a message over a channel:
    /// `CHANNEL_SEND(handle, ptr, len, flags)`.
    pub const CHANNEL_SEND: u64 = 16;
    /// Receive a message from a channel:
    /// `CHANNEL_RECV(handle, ptr, capacity, flags)`.
    pub const CHANNEL_RECV: u64 = 17;
    /// Wait for events with a deadline:
    /// `EVENT_WAIT(handle, event_mask, deadline_ns, out_record_ptr)`.
    pub const EVENT_WAIT: u64 = 18;
    /// Open a path relative to a directory handle (reserved).
    pub const FS_OPEN: u64 = 19;
    /// Read from a file handle (reserved).
    pub const FS_READ: u64 = 20;
    /// Write to a file handle (reserved).
    pub const FS_WRITE: u64 = 21;
    /// Query file metadata (reserved).
    pub const FS_STAT: u64 = 22;
    /// Enumerate a directory handle (reserved).
    pub const FS_READDIR: u64 = 23;
    /// Create a timer handle (reserved).
    pub const TIMER_CREATE: u64 = 24;
    /// Arm or disarm a timer handle (reserved).
    pub const TIMER_SET: u64 = 25;
    /// First unassigned number; new calls start here.
    pub const NEXT: u64 = 26;
}

/// Feature bits reported by [`nr::VERSION`].
pub mod feature {
    /// Handles with explicit rights and generation.
    pub const HANDLES: u64 = 1 << 0;
    /// Bounded IPC message channels (`CHANNEL_*`).
    pub const IPC: u64 = 1 << 1;
    /// Event queues and deadline waits.
    pub const EVENT_QUEUE: u64 = 1 << 2;
    /// Handle-relative filesystem calls.
    pub const HANDLE_FS: u64 = 1 << 3;
    /// Typed timer handles.
    pub const TIMERS: u64 = 1 << 4;
    /// Async/batched network operations (reserved).
    pub const ASYNC_SOCKETS: u64 = 1 << 5;
    /// Validated console writes (`CONSOLE_WRITE`).
    pub const CONSOLE: u64 = 1 << 6;
    /// Monotonic and realtime clocks (`TIME_*`).
    pub const TIME: u64 = 1 << 7;
    /// Handle-scoped VmObject mappings and protection changes (`VM_*`).
    pub const VM: u64 = 1 << 8;
    /// All features actually offered by KNA-1.0 in this kernel build.
    ///
    /// `ASYNC_SOCKETS` keeps its reserved bit position and is not advertised
    /// until its neutral service exists. `TASK_SPAWN` also remains reserved.
    pub const KNA1: u64 = HANDLES | IPC | EVENT_QUEUE | HANDLE_FS | TIMERS | VM | CONSOLE | TIME;
}

/// Maximum path length accepted by `FS_OPEN` (excluding the NUL).
pub const FS_PATH_MAX: usize = 4096;
/// Maximum bytes moved by one `FS_READ` or `FS_WRITE` call.
pub const FS_IO_MAX: usize = 64 * 1024;
/// Neutral open flags accepted by `FS_OPEN` in KNA-1.0.
pub const OPEN_FLAGS_SUPPORTED: u32 = OpenFlags::WRONLY.bits()
    | OpenFlags::RDWR.bits()
    | OpenFlags::CREAT.bits()
    | OpenFlags::EXCL.bits()
    | OpenFlags::TRUNC.bits()
    | OpenFlags::APPEND.bits()
    | OpenFlags::DIRECTORY.bits()
    | OpenFlags::NOFOLLOW.bits();

/// Validate the neutral open-flag subset implemented by `FS_OPEN`.
pub fn validate_open_flags(flags: OpenFlags) -> KvResult<OpenFlags> {
    if flags.bits() & !OPEN_FLAGS_SUPPORTED != 0 || flags.bits() & 0o3 == 0o3 {
        return Err(crate::KvError::InvalidArgument);
    }
    Ok(flags)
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
        assert_eq!(
            version.features & feature::EVENT_QUEUE,
            feature::EVENT_QUEUE
        );
        assert_eq!(version.features & feature::HANDLE_FS, feature::HANDLE_FS);
        assert_eq!(version.features & feature::TIMERS, feature::TIMERS);
        assert_eq!(version.features & feature::VM, feature::VM);
        assert_eq!(version.features & feature::CONSOLE, feature::CONSOLE);
        assert_eq!(version.features & feature::TIME, feature::TIME);
        assert_eq!(feature::KNA1 & feature::ASYNC_SOCKETS, 0);
        assert_eq!(feature::VM, 1 << 8);
    }

    #[test]
    fn open_flags_subset_is_closed() {
        assert_eq!(
            validate_open_flags(OpenFlags::RDWR | OpenFlags::CREAT | OpenFlags::TRUNC),
            Ok(OpenFlags::RDWR | OpenFlags::CREAT | OpenFlags::TRUNC)
        );
        assert_eq!(
            validate_open_flags(OpenFlags::DIRECTORY | OpenFlags::NOFOLLOW),
            Ok(OpenFlags::DIRECTORY | OpenFlags::NOFOLLOW)
        );
        assert_eq!(
            validate_open_flags(OpenFlags(0o3)),
            Err(crate::KvError::InvalidArgument)
        );
        assert_eq!(
            validate_open_flags(OpenFlags::PATH),
            Err(crate::KvError::InvalidArgument)
        );
        assert_eq!(
            validate_open_flags(OpenFlags::NONBLOCK),
            Err(crate::KvError::InvalidArgument)
        );
        assert_eq!(FS_PATH_MAX, 4096);
        assert_eq!(FS_IO_MAX, 64 * 1024);
    }

    #[test]
    fn syscall_request_layout() {
        assert_eq!(core::mem::size_of::<SyscallRequest>(), 56);
        assert_eq!(core::mem::offset_of!(SyscallRequest, args), 8);
    }
    #[test]
    fn hub_fd_handles_close_only_on_last_reference() {
        use crate::KvError;
        use crate::handle::{ObjectKind, Rights};
        use crate::ipc_hub::{ClosedTarget, FsHandle, IpcHub};
        const OWNER: u64 = 7;
        let mut hub = IpcHub::new();
        let rights = Rights::READ | Rights::WRITE;
        let handle = hub.create_fd_handle(OWNER, 0, 5, false, rights).unwrap();
        assert_eq!(
            hub.info(OWNER, handle).unwrap().kind,
            ObjectKind::File as u16
        );
        assert_eq!(
            hub.fs_handle(OWNER, handle),
            Ok(FsHandle {
                slot: 0,
                fd: 5,
                directory: false,
                rights
            })
        );
        let dup = hub.dup(OWNER, handle, Rights::READ).unwrap();
        assert_eq!(hub.close_detailed(OWNER, handle), Ok(ClosedTarget::None));
        assert_eq!(
            hub.close_detailed(OWNER, dup),
            Ok(ClosedTarget::Fd { slot: 0, fd: 5 })
        );
        assert_eq!(hub.close_detailed(OWNER, dup), Err(KvError::BadHandle));
        let dir = hub
            .create_fd_handle(OWNER, 1, 9, true, Rights::READ)
            .unwrap();
        assert_eq!(
            hub.info(OWNER, dir).unwrap().kind,
            ObjectKind::Directory as u16
        );
        assert!(hub.fs_handle(OWNER, dir).unwrap().directory);
        let mut out = [ClosedTarget::None; 4];
        assert_eq!(hub.release_owner_targets(OWNER, &mut out), 1);
        assert_eq!(out[0], ClosedTarget::Fd { slot: 1, fd: 9 });
        assert_eq!(hub.fs_handle(OWNER, dir), Err(KvError::BadHandle));
        // Owner release (EXIT path) frees duplicated FDs once.
        let owner = OWNER + 1;
        let first = hub.create_fd_handle(owner, 2, 7, false, rights).unwrap();
        let _dup = hub.dup(owner, first, Rights::READ).unwrap();
        let mut out = [ClosedTarget::None; 4];
        assert_eq!(hub.release_owner_targets(owner, &mut out), 1);
        assert_eq!(out[0], ClosedTarget::Fd { slot: 2, fd: 7 });
    }

    #[test]
    fn hub_handle_quota_is_bounded_and_reusable() {
        use crate::KvError;
        use crate::ipc_hub::{IpcHub, MAX_HANDLES};
        const OWNER: u64 = 7;
        let mut hub = IpcHub::new();
        for _ in 0..MAX_HANDLES {
            hub.create_vm(
                OWNER,
                crate::memory::VM_PAGE_SIZE,
                crate::memory::VmMapFlags::NONE,
            )
            .unwrap();
        }
        assert_eq!(
            hub.create_vm(
                OWNER,
                crate::memory::VM_PAGE_SIZE,
                crate::memory::VmMapFlags::NONE
            ),
            Err(KvError::NoMemory)
        );
        assert_eq!(hub.release_owner_targets(OWNER, &mut []), 0);
        assert!(hub.create_timer(OWNER).is_ok());
        hub.release_owner(OWNER);
    }

    #[test]
    fn hub_timer_close_releases_slot_for_reuse() {
        use crate::handle::Handle;
        use crate::ipc_hub::{IpcHub, MAX_TIMERS};
        const OWNER: u64 = 7;
        let mut hub = IpcHub::new();
        let mut handles = [Handle::NULL; MAX_TIMERS];
        for handle in &mut handles {
            *handle = hub.create_timer(OWNER).unwrap();
        }
        assert_eq!(hub.create_timer(OWNER), Err(crate::KvError::NoMemory));
        for handle in handles {
            hub.close(OWNER, handle).unwrap();
        }
        assert!(hub.create_timer(OWNER).is_ok());
    }

    #[test]
    fn hub_channel_roundtrip_and_handle_lifecycle() {
        use crate::KvError;
        use crate::handle::Rights;
        use crate::ipc::{ChannelFlags, ChannelLimits, EventMask};
        use crate::ipc_hub::IpcHub;
        const OWNER: u64 = 7;
        let mut ipc = IpcHub::new();
        let (first, second) = ipc
            .create_channel(
                OWNER,
                ChannelLimits {
                    max_messages: 2,
                    max_bytes: 32,
                },
            )
            .unwrap();
        assert_ne!(first, second);
        let info = ipc.info(OWNER, first).unwrap();
        assert_eq!(info.kind, crate::ObjectKind::Channel as u16);
        assert_eq!(
            info.rights,
            Rights::READ | Rights::WRITE | Rights::WAIT | Rights::TRANSFER
        );
        assert_eq!(ipc.info(OWNER + 1, first), Err(KvError::BadHandle));
        let readable_only = ipc.dup(OWNER, first, Rights::READ).unwrap();
        assert_eq!(ipc.info(OWNER, readable_only).unwrap().rights, Rights::READ);
        assert_eq!(
            ipc.dup(OWNER, first, Rights::READ | Rights::ADMIN),
            Err(KvError::InvalidArgument)
        );
        let duplicate = ipc.dup(OWNER, first, Rights::NONE).unwrap();
        ipc.send(OWNER, first, b"hello", ChannelFlags::NONBLOCK)
            .unwrap();
        let message = ipc.recv(OWNER, second, 8, ChannelFlags::NONBLOCK).unwrap();
        assert_eq!(message.bytes(), b"hello");
        assert_eq!(
            ipc.send(OWNER, readable_only, b"x", ChannelFlags::NONBLOCK),
            Err(KvError::PermissionDenied)
        );
        assert_eq!(
            ipc.recv(OWNER, second, 1, ChannelFlags::NONBLOCK).err(),
            Some(KvError::WouldBlock)
        );
        ipc.close(OWNER, first).unwrap();
        ipc.close(OWNER, duplicate).unwrap();
        ipc.close(OWNER, readable_only).unwrap();
        assert_eq!(
            ipc.send(OWNER, second, b"x", ChannelFlags::NONBLOCK),
            Err(KvError::BrokenPipe)
        );
        let record = ipc
            .ready_events(OWNER, second, EventMask::CLOSED)
            .unwrap()
            .expect("closed event");
        assert_eq!(record.events, EventMask::CLOSED);
        ipc.close(OWNER, second).unwrap();
        assert_eq!(ipc.info(OWNER, second), Err(KvError::BadHandle));
    }

    #[test]
    fn hub_channel_bounds_and_owner_release() {
        use crate::KvError;
        use crate::ipc::{ChannelFlags, ChannelLimits, EventMask};
        use crate::ipc_hub::{IpcHub, MAX_MESSAGE_BYTES, MAX_MESSAGES_PER_QUEUE, MAX_QUEUE_BYTES};
        const OWNER: u64 = 11;
        let mut ipc = IpcHub::new();
        assert_eq!(
            ipc.create_channel(
                OWNER,
                ChannelLimits {
                    max_messages: 0,
                    max_bytes: 16
                }
            ),
            Err(KvError::InvalidArgument)
        );
        let (a, b) = ipc
            .create_channel(
                OWNER,
                ChannelLimits {
                    max_messages: MAX_MESSAGES_PER_QUEUE,
                    max_bytes: MAX_QUEUE_BYTES,
                },
            )
            .unwrap();
        for _ in 0..MAX_MESSAGES_PER_QUEUE {
            ipc.send(OWNER, a, b"ok", ChannelFlags::NONE).unwrap();
        }
        assert_eq!(
            ipc.send(OWNER, a, b"ok", ChannelFlags::NONE),
            Err(KvError::WouldBlock)
        );
        assert_eq!(
            ipc.send(OWNER, a, &[0u8; MAX_MESSAGE_BYTES + 1], ChannelFlags::NONE),
            Err(KvError::MessageTooLong)
        );
        assert_eq!(
            ipc.recv(OWNER, b, 1, ChannelFlags::NONBLOCK).err(),
            Some(KvError::RangeError)
        );
        let record = ipc
            .ready_events(OWNER, b, EventMask::READABLE)
            .unwrap()
            .expect("readable");
        assert_eq!(record.events, EventMask::READABLE);
        assert_eq!(
            ipc.ready_events(OWNER, a, EventMask::NONE),
            Err(KvError::InvalidArgument)
        );
        let (other_a, other_b) = ipc
            .create_channel(
                OWNER + 1,
                ChannelLimits {
                    max_messages: 1,
                    max_bytes: 8,
                },
            )
            .unwrap();
        ipc.release_owner(OWNER);
        assert_eq!(ipc.info(OWNER, a), Err(KvError::BadHandle));
        assert!(ipc.info(OWNER + 1, other_a).is_ok());
        ipc.release_owner(OWNER + 1);
        assert_eq!(ipc.info(OWNER + 1, other_b), Err(KvError::BadHandle));
    }
}
