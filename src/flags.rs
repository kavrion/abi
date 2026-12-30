//! Neutral flag types for open, access and extended attributes (KNA-1).
//!
//! The bit values below are the explicit KNA-1 contract. [`OpenFlags`] uses
//! the low two bits as the access mode (`RDONLY=0`, `WRONLY=1`, `RDWR=2`;
//! `3` is invalid) and fixes the remaining open flag bits in a layout
//! compatible with the Linux x86_64 `O_*` flags. The values are stable and
//! must not be renumbered without changing the KNA-1 contract; the optional
//! `abi-linux` personality still performs explicit Linux-to-neutral and
//! neutral-to-Linux conversions at its syscall boundary instead of assuming
//! raw bit identity.
//!
//! KNA-1 open flag values: `RDONLY=0o0`, `WRONLY=0o1`, `RDWR=0o2`,
//! `CREAT=0o100`, `EXCL=0o200`, `NOCTTY=0o400`, `TRUNC=0o1000`,
//! `APPEND=0o2000`, `NONBLOCK=0o4000`, `DSYNC=0o10000`, `FASYNC=0o20000`,
//! `DIRECT=0o40000`, `LARGEFILE=0o100000`, `DIRECTORY=0o200000`,
//! `NOFOLLOW=0o400000`, `NOATIME=0o1000000`, `CLOEXEC=0o2000000`,
//! `SYNC=0o4010000`, `PATH=0o10000000` and `TMPFILE=0o20200000`.
//!
//! [`AccessMode`] carries the `access(2)` permission bits (`READ=4`, `WRITE=2`,
//! `EXEC=1`, `F_OK=0`), also compatible with the Linux `R_OK`/`W_OK`/`X_OK`/
//! `F_OK` values. Extended-attribute flags and limits are declared in
//! [`xattr`].

macro_rules! flags {
    ($name:ident, $ty:ty, [$($flag:ident = $value:expr),* $(,)?]) => {
        #[repr(transparent)]
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
        pub struct $name(pub $ty);

        impl $name {
            $(pub const $flag: Self = Self($value);)*

            pub const fn empty() -> Self {
                Self(0)
            }

            pub const fn bits(self) -> $ty {
                self.0
            }

            pub const fn contains(self, other: Self) -> bool {
                (self.0 & other.0) == other.0
            }

            pub const fn union(self, other: Self) -> Self {
                Self(self.0 | other.0)
            }

            pub const fn intersection(self, other: Self) -> Self {
                Self(self.0 & other.0)
            }
        }

        impl core::ops::BitOr for $name {
            type Output = Self;
            fn bitor(self, rhs: Self) -> Self {
                Self(self.0 | rhs.0)
            }
        }

        impl core::ops::BitOrAssign for $name {
            fn bitor_assign(&mut self, rhs: Self) {
                self.0 |= rhs.0;
            }
        }

        impl core::ops::BitAnd for $name {
            type Output = Self;
            fn bitand(self, rhs: Self) -> Self {
                Self(self.0 & rhs.0)
            }
        }
    };
}

flags!(
    OpenFlags,
    u32,
    [
        RDONLY = 0o0,
        WRONLY = 0o1,
        RDWR = 0o2,
        CREAT = 0o100,
        EXCL = 0o200,
        NOCTTY = 0o400,
        TRUNC = 0o1000,
        APPEND = 0o2000,
        NONBLOCK = 0o4000,
        DSYNC = 0o10000,
        FASYNC = 0o20000,
        DIRECT = 0o40000,
        LARGEFILE = 0o100000,
        DIRECTORY = 0o200000,
        NOFOLLOW = 0o400000,
        NOATIME = 0o1000000,
        CLOEXEC = 0o2000000,
        SYNC = 0o4010000,
        PATH = 0o10000000,
        TMPFILE = 0o20200000,
    ]
);

// Access-mode permission bits for `access(2)`.
// The low three bits are a flag set: `F_OK = 0` (existence only),
// `EXEC = 1`, `WRITE = 2` and `READ = 4`; combinations such as `READ|WRITE`
// are valid. Bits outside `0o7` are outside the contract.
flags!(AccessMode, u32, [READ = 4, WRITE = 2, EXEC = 1, F_OK = 0,]);

/// Extended attribute flags and limits.
pub mod xattr {
    /// Fail with `AlreadyExists` when the attribute already exists.
    pub const CREATE: u32 = 1;
    /// Fail with `NoData` when the attribute does not exist.
    pub const REPLACE: u32 = 2;
    /// Maximum accepted attribute name length.
    pub const NAME_MAX: usize = 255;
    /// Maximum accepted attribute value size.
    pub const SIZE_MAX: usize = 64 * 1024;
    /// Maximum accepted attribute listing size.
    pub const LIST_MAX: usize = 64 * 1024;
}

/// Create-only extended attribute flag.
pub const XATTR_CREATE: u32 = xattr::CREATE;
/// Replace-only extended attribute flag.
pub const XATTR_REPLACE: u32 = xattr::REPLACE;
/// Maximum accepted extended attribute name length.
pub const XATTR_NAME_MAX: usize = xattr::NAME_MAX;
/// Maximum accepted extended attribute value size.
pub const XATTR_SIZE_MAX: usize = xattr::SIZE_MAX;
/// Maximum accepted extended attribute listing size.
pub const XATTR_LIST_MAX: usize = xattr::LIST_MAX;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_union_and_contains() {
        let flags = OpenFlags::CREAT | OpenFlags::WRONLY | OpenFlags::TRUNC;
        assert!(flags.contains(OpenFlags::CREAT));
        assert!(flags.contains(OpenFlags::WRONLY));
        assert!(!flags.contains(OpenFlags::APPEND));
        assert_eq!(flags.bits(), 0o1 | 0o100 | 0o1000);
        assert_eq!(AccessMode::READ.bits(), 4);
        assert_eq!(AccessMode::WRITE.bits(), 2);
        assert_eq!(AccessMode::EXEC.bits(), 1);
    }

    #[test]
    fn kna1_open_flag_values_are_explicit_and_consistent() {
        let open_flags = [
            (OpenFlags::RDONLY, 0o0),
            (OpenFlags::WRONLY, 0o1),
            (OpenFlags::RDWR, 0o2),
            (OpenFlags::CREAT, 0o100),
            (OpenFlags::EXCL, 0o200),
            (OpenFlags::NOCTTY, 0o400),
            (OpenFlags::TRUNC, 0o1000),
            (OpenFlags::APPEND, 0o2000),
            (OpenFlags::NONBLOCK, 0o4000),
            (OpenFlags::DSYNC, 0o10000),
            (OpenFlags::FASYNC, 0o20000),
            (OpenFlags::DIRECT, 0o40000),
            (OpenFlags::LARGEFILE, 0o100000),
            (OpenFlags::DIRECTORY, 0o200000),
            (OpenFlags::NOFOLLOW, 0o400000),
            (OpenFlags::NOATIME, 0o1000000),
            (OpenFlags::CLOEXEC, 0o2000000),
            (OpenFlags::SYNC, 0o4010000),
            (OpenFlags::PATH, 0o10000000),
            (OpenFlags::TMPFILE, 0o20200000),
        ];
        for (flag, expected) in open_flags {
            assert_eq!(flag.bits(), expected);
        }
        assert_eq!(OpenFlags::empty().bits(), 0);
        assert_eq!(OpenFlags::RDONLY.bits(), 0);
        assert_eq!(OpenFlags::WRONLY.bits() | OpenFlags::RDWR.bits(), 0o3);
        assert!(OpenFlags::SYNC.contains(OpenFlags::DSYNC));
        assert!(OpenFlags::TMPFILE.contains(OpenFlags::DIRECTORY));
        assert!(!OpenFlags::RDWR.contains(OpenFlags::WRONLY));
    }

    #[test]
    fn kna1_access_mode_values_are_explicit() {
        assert_eq!(AccessMode::F_OK.bits(), 0);
        assert_eq!(AccessMode::EXEC.bits(), 1);
        assert_eq!(AccessMode::WRITE.bits(), 2);
        assert_eq!(AccessMode::READ.bits(), 4);
        assert_eq!(
            AccessMode::READ.bits() | AccessMode::WRITE.bits() | AccessMode::EXEC.bits(),
            0o7
        );
        assert!(AccessMode::empty().contains(AccessMode::F_OK));
        assert!(!AccessMode::READ.contains(AccessMode::WRITE));
    }

    #[test]
    fn xattr_limits_are_bounded() {
        assert_eq!(XATTR_CREATE, 1);
        assert_eq!(XATTR_REPLACE, 2);
        assert_eq!(XATTR_NAME_MAX, 255);
        assert_eq!(XATTR_SIZE_MAX, 64 * 1024);
        assert_eq!(XATTR_LIST_MAX, 64 * 1024);
    }
}
