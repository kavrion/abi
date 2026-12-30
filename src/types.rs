//! Neutral scalar types, time and credentials.
//!
//! Newtypes keep syscall arguments from being mixed up at compile time. The
//! layouts are architecture-independent (fixed-width fields); x86_64 and
//! aarch64 share the same KNA-1 contract.

use crate::{KvError, KvResult};

/// Process identifier.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Pid(pub i32);

/// User identifier.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Uid(pub u32);

/// Group identifier.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Gid(pub u32);

/// File type and permission bits.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Mode(pub u32);

/// Device identifier.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Dev(pub u64);

/// Inode identifier.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Ino(pub u64);

/// Byte offset.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Off(pub i64);

/// Byte length.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Size(pub usize);

/// Clock selector.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct ClockId(pub i32);

macro_rules! scalar_impl {
    ($name:ident, $ty:ty) => {
        impl $name {
            pub const fn new(value: $ty) -> Self {
                Self(value)
            }

            pub const fn get(self) -> $ty {
                self.0
            }
        }
    };
}

scalar_impl!(Pid, i32);
scalar_impl!(Uid, u32);
scalar_impl!(Gid, u32);
scalar_impl!(Mode, u32);
scalar_impl!(Dev, u64);
scalar_impl!(Ino, u64);
scalar_impl!(Off, i64);
scalar_impl!(Size, usize);
scalar_impl!(ClockId, i32);

/// Nanoseconds per second.
pub const NSEC_PER_SEC: i64 = 1_000_000_000;

/// Neutral timestamp with nanosecond precision.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Timespec {
    pub tv_sec: i64,
    pub tv_nsec: i64,
}

impl Timespec {
    pub const ZERO: Self = Self {
        tv_sec: 0,
        tv_nsec: 0,
    };

    pub const fn new(tv_sec: i64, tv_nsec: i64) -> Self {
        Self { tv_sec, tv_nsec }
    }

    pub const fn from_nanos(nanos: i64) -> Self {
        Self {
            tv_sec: nanos.div_euclid(NSEC_PER_SEC),
            tv_nsec: nanos.rem_euclid(NSEC_PER_SEC),
        }
    }

    pub const fn as_nanos(self) -> i128 {
        (self.tv_sec as i128) * (NSEC_PER_SEC as i128) + (self.tv_nsec as i128)
    }
}

/// Sender/peer credentials attached to IPC endpoints and socket messages.
///
/// `pid` is the sender process identifier, `uid` its effective user ID and
/// `gid` its effective group ID. This is a neutral internal model with no
/// guaranteed C or binary wire layout; ABI personalities provide their own
/// wire types and explicit conversions (for example Linux `struct ucred` in
/// `abi-linux`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PeerCredentials {
    pub pid: i32,
    pub uid: u32,
    pub gid: u32,
}

impl PeerCredentials {
    pub const fn new(pid: i32, uid: u32, gid: u32) -> Self {
        Self { pid, uid, gid }
    }
}

/// Nanoseconds in one second as an unsigned conversion factor.
pub const NSEC_PER_SEC_U64: u64 = 1_000_000_000;
/// Microseconds per second.
pub const USEC_PER_SEC: i64 = 1_000_000;

/// Neutral clock selectors.
pub const CLOCK_REALTIME: i32 = 0;
pub const CLOCK_MONOTONIC: i32 = 1;
pub const CLOCK_PROCESS_CPUTIME_ID: i32 = 2;
pub const CLOCK_THREAD_CPUTIME_ID: i32 = 3;
pub const CLOCK_MONOTONIC_RAW: i32 = 4;
pub const CLOCK_REALTIME_COARSE: i32 = 5;
pub const CLOCK_MONOTONIC_COARSE: i32 = 6;
pub const CLOCK_BOOTTIME: i32 = 7;

/// Seek reference points shared by the VFS and native file handles.
pub mod seek {
    pub const SET: i32 = 0;
    pub const CUR: i32 = 1;
    pub const END: i32 = 2;
}

/// File kind reported by `FS_STAT` and `FS_READDIR`.
#[repr(u16)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FileKind {
    /// Unrecognized or missing file type.
    #[default]
    Unknown = 0,
    /// Regular file.
    File = 1,
    /// Directory.
    Directory = 2,
    /// Symbolic link.
    Symlink = 3,
    /// Character device.
    CharDevice = 4,
    /// Block device.
    BlockDevice = 5,
    /// Named pipe.
    Fifo = 6,
    /// Socket node.
    Socket = 7,
}

/// Current version of [`FileMetadata`].
pub const FILE_METADATA_VERSION: u16 = 1;

/// Neutral file metadata returned by `FS_STAT`.
///
/// `mode` carries only the low permission bits (0o7777); the file type is
/// reported separately through `kind`. Timestamps use independent neutral
/// seconds/nanoseconds values.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FileMetadata {
    pub dev: u64,
    pub rdev: u64,
    pub ino: u64,
    pub size: u64,
    pub blocks: u64,
    pub mode: u32,
    pub uid: u32,
    pub gid: u32,
    pub nlink: u32,
    pub kind: FileKind,
    pub version: u16,
    pub reserved: u32,
    pub atime: Timespec,
    pub mtime: Timespec,
    pub ctime: Timespec,
}

/// Maximum file-name length accepted in a directory entry record.
pub const FS_NAME_MAX: usize = 255;

/// Size of the fixed [`FsDirEntry`] header that precedes the name bytes.
pub const FS_DIRENTRY_HEADER_SIZE: usize = 24;

/// Fixed header of one `FS_READDIR` record.
///
/// The UTF-8 name bytes follow the header, `name_len` bytes long, with no
/// trailing NUL or padding required. `cookie` is the cursor value for the next
/// entry.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FsDirEntry {
    pub ino: u64,
    pub cookie: u64,
    pub kind: FileKind,
    pub name_len: u16,
    pub reserved: u32,
}

impl FsDirEntry {
    /// Build a directory entry header.
    pub const fn new(ino: u64, cookie: u64, kind: FileKind, name_len: u16) -> Self {
        Self {
            ino,
            cookie,
            kind,
            name_len,
            reserved: 0,
        }
    }

    /// Encode the header in little-endian order into `out`.
    pub fn encode(self, out: &mut [u8]) -> KvResult<usize> {
        if out.len() < FS_DIRENTRY_HEADER_SIZE {
            return Err(KvError::RangeError);
        }
        out[0..8].copy_from_slice(&self.ino.to_le_bytes());
        out[8..16].copy_from_slice(&self.cookie.to_le_bytes());
        out[16..18].copy_from_slice(&(self.kind as u16).to_le_bytes());
        out[18..20].copy_from_slice(&self.name_len.to_le_bytes());
        out[20..24].copy_from_slice(&self.reserved.to_le_bytes());
        Ok(FS_DIRENTRY_HEADER_SIZE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::size_of;

    #[test]
    fn scalar_newtypes_are_transparent() {
        assert_eq!(size_of::<Pid>(), size_of::<i32>());
        assert_eq!(size_of::<Uid>(), size_of::<u32>());
        assert_eq!(size_of::<Mode>(), size_of::<u32>());
        assert_eq!(size_of::<Off>(), size_of::<i64>());
        assert_eq!(Pid::new(7).get(), 7);
        assert_eq!(Mode::new(0o644).get(), 0o644);
    }

    #[test]
    fn timespec_layout_and_peer_credentials_model() {
        assert_eq!(size_of::<Timespec>(), 16);
        assert_eq!(core::mem::offset_of!(Timespec, tv_sec), 0);
        assert_eq!(core::mem::offset_of!(Timespec, tv_nsec), 8);
        assert_eq!(Timespec::from_nanos(1_500_000_001).tv_sec, 1);
        assert_eq!(Timespec::from_nanos(1_500_000_001).tv_nsec, 500_000_001);
        assert_eq!(Timespec::ZERO.as_nanos(), 0);
        // The neutral credential model has no wire layout contract; ABI
        // personalities own and test their own wire encoding.
        let creds = PeerCredentials::new(-1, 1000, 1001);
        assert_eq!((creds.pid, creds.uid, creds.gid), (-1, 1000, 1001));
        assert_eq!(
            creds,
            PeerCredentials {
                pid: -1,
                uid: 1000,
                gid: 1001,
            }
        );
    }

    #[test]
    fn neutral_clock_constants() {
        assert_eq!(USEC_PER_SEC, 1_000_000);
        assert_eq!(CLOCK_REALTIME, 0);
        assert_eq!(CLOCK_MONOTONIC, 1);
        assert_eq!(CLOCK_BOOTTIME, 7);
    }

    #[test]
    fn file_metadata_and_dirent_layouts() {
        assert_eq!(size_of::<FileKind>(), 2);
        assert_eq!(FileKind::Unknown as u16, 0);
        assert_eq!(FileKind::Socket as u16, 7);
        assert_eq!(size_of::<FileMetadata>(), 112);
        assert_eq!(core::mem::offset_of!(FileMetadata, dev), 0);
        assert_eq!(core::mem::offset_of!(FileMetadata, blocks), 32);
        assert_eq!(core::mem::offset_of!(FileMetadata, mode), 40);
        assert_eq!(core::mem::offset_of!(FileMetadata, nlink), 52);
        assert_eq!(core::mem::offset_of!(FileMetadata, kind), 56);
        assert_eq!(core::mem::offset_of!(FileMetadata, version), 58);
        assert_eq!(core::mem::offset_of!(FileMetadata, reserved), 60);
        assert_eq!(core::mem::offset_of!(FileMetadata, atime), 64);
        assert_eq!(core::mem::offset_of!(FileMetadata, mtime), 80);
        assert_eq!(core::mem::offset_of!(FileMetadata, ctime), 96);
        assert_eq!(size_of::<FsDirEntry>(), FS_DIRENTRY_HEADER_SIZE);
        assert_eq!(core::mem::offset_of!(FsDirEntry, ino), 0);
        assert_eq!(core::mem::offset_of!(FsDirEntry, cookie), 8);
        assert_eq!(core::mem::offset_of!(FsDirEntry, kind), 16);
        assert_eq!(core::mem::offset_of!(FsDirEntry, name_len), 18);
        assert_eq!(core::mem::offset_of!(FsDirEntry, reserved), 20);
        let entry = FsDirEntry::new(0x1122_3344_5566_7788, 9, FileKind::File, 3);
        let mut bytes = [0u8; FS_DIRENTRY_HEADER_SIZE];
        assert_eq!(entry.encode(&mut bytes), Ok(FS_DIRENTRY_HEADER_SIZE));
        assert_eq!(&bytes[0..8], &0x1122_3344_5566_7788u64.to_le_bytes());
        assert_eq!(&bytes[8..16], &9u64.to_le_bytes());
        assert_eq!(&bytes[16..18], &1u16.to_le_bytes());
        assert_eq!(&bytes[18..20], &3u16.to_le_bytes());
        assert_eq!(&bytes[20..24], &[0, 0, 0, 0]);
        assert_eq!(entry.encode(&mut bytes[..23]), Err(KvError::RangeError));
    }
}
