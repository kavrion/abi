//! Neutral mount attribute bits.
//!
//! These are internal VFS attribute bits. The optional `abi-linux` layer
//! owns the Linux `MOUNT_ATTR_*` and `MS_*` translations.

/// Read-only mount.
pub const RDONLY: u32 = 0x0000_0001;
/// Ignore set-user-ID/set-group-ID bits.
pub const NOSUID: u32 = 0x0000_0002;
/// Disallow device nodes.
pub const NODEV: u32 = 0x0000_0004;
/// Disallow execution.
pub const NOEXEC: u32 = 0x0000_0008;
/// Mask of access-time policy bits.
pub const ATIME_MASK: u32 = 0x0000_0070;
/// Update access time relative to modification/change time.
pub const RELATIME: u32 = 0x0000_0000;
/// Never update access time.
pub const NOATIME: u32 = 0x0000_0010;
/// Update access time on every read.
pub const STRICTATIME: u32 = 0x0000_0020;
/// Do not update directory access time.
pub const NODIRATIME: u32 = 0x0000_0080;
/// Identifier-mapped mount (reserved until user namespaces exist).
pub const IDMAP: u32 = 0x0010_0000;
/// Do not follow symlinks on this mount.
pub const NOSYMFOLLOW: u32 = 0x0020_0000;

/// Attributes understood by the neutral VFS.
pub const SUPPORTED: u32 = RDONLY | NOSUID | NODEV | NOEXEC | ATIME_MASK | NODIRATIME | NOSYMFOLLOW;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atime_bits_are_bounded() {
        assert_eq!(ATIME_MASK & (NOATIME | STRICTATIME), NOATIME | STRICTATIME);
        assert_eq!(RELATIME, 0);
        assert_eq!(SUPPORTED & IDMAP, 0);
        assert_eq!(SUPPORTED & NOSYMFOLLOW, NOSYMFOLLOW);
    }
}
