//! Neutral mount attribute bits (KNA-1 contract).
//!
//! These are the stable KNA-1 VFS mount attribute bits. Their values are
//! deliberately compatible with the Linux `MOUNT_ATTR_*` bit positions
//! (`RDONLY=0x1` through `NOSYMFOLLOW=0x200000`), and the atime selector is
//! the three-bit mask `ATIME_MASK=0x70` with `RELATIME=0`, `NOATIME=0x10`
//! and `STRICTATIME=0x20`. The optional `abi-linux` layer owns the explicit
//! Linux `MOUNT_ATTR_*` and `MS_*` translation boundary in
//! `abi-linux/src/mount.rs` instead of relying on raw identity casts.
//!
//! `SUPPORTED` lists the attributes the neutral VFS accepts; `IDMAP` is
//! reserved for user namespaces and must be rejected by validators until
//! those exist.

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

    #[test]
    fn kna1_mount_attribute_bits_are_explicit_contract() {
        assert_eq!(RDONLY, 0x0000_0001);
        assert_eq!(NOSUID, 0x0000_0002);
        assert_eq!(NODEV, 0x0000_0004);
        assert_eq!(NOEXEC, 0x0000_0008);
        assert_eq!(ATIME_MASK, 0x0000_0070);
        assert_eq!(RELATIME, 0x0000_0000);
        assert_eq!(NOATIME, 0x0000_0010);
        assert_eq!(STRICTATIME, 0x0000_0020);
        assert_eq!(NODIRATIME, 0x0000_0080);
        assert_eq!(IDMAP, 0x0010_0000);
        assert_eq!(NOSYMFOLLOW, 0x0020_0000);
        assert_eq!(
            SUPPORTED,
            RDONLY | NOSUID | NODEV | NOEXEC | ATIME_MASK | NODIRATIME | NOSYMFOLLOW
        );
        assert_eq!(
            SUPPORTED,
            0x0000_0001
                | 0x0000_0002
                | 0x0000_0004
                | 0x0000_0008
                | 0x0000_0070
                | 0x0000_0080
                | 0x0020_0000
        );
        assert_eq!(ATIME_MASK & NOATIME, NOATIME);
        assert_eq!(ATIME_MASK & STRICTATIME, STRICTATIME);
        assert_eq!(ATIME_MASK & 0x40, 0x40);
        assert_eq!(NOATIME & STRICTATIME, 0);
        assert_eq!(
            RDONLY & NOSUID & NODEV & NOEXEC & NODIRATIME & NOSYMFOLLOW,
            0
        );
    }
}
