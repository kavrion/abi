//! Neutral flag types for open, access and extended attributes.
//!
//! The bit values are opaque to the neutral core. The `abi-linux` personality
//! translates its userspace flags into these values at the syscall boundary;
//! starting with identical bit positions keeps the transition lossless while
//! the native ABI keeps its own documented values.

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
        TRUNC = 0o1000,
        APPEND = 0o2000,
        NONBLOCK = 0o4000,
        DSYNC = 0o10000,
        DIRECT = 0o40000,
        DIRECTORY = 0o200000,
        NOFOLLOW = 0o400000,
        CLOEXEC = 0o2000000,
        SYNC = 0o4010000,
        PATH = 0o10000000,
        TMPFILE = 0o20200000,
    ]
);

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
    fn xattr_limits_are_bounded() {
        assert_eq!(XATTR_CREATE, 1);
        assert_eq!(XATTR_REPLACE, 2);
        assert_eq!(XATTR_NAME_MAX, 255);
        assert_eq!(XATTR_SIZE_MAX, 64 * 1024);
        assert_eq!(XATTR_LIST_MAX, 64 * 1024);
    }
}
