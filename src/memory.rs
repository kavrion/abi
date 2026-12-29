//! Neutral memory protection and mapping flags for KNA-1.
//!
//! W^X is enforced by requiring explicit execute mapping of an executable
//! alias rather than mixing write and execute in the same protection value.

use crate::KvError;

/// Memory protection bits.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct VmProtection(pub u32);

impl VmProtection {
    pub const NONE: Self = Self(0);
    pub const READ: Self = Self(1 << 0);
    pub const WRITE: Self = Self(1 << 1);
    pub const EXEC: Self = Self(1 << 2);

    pub const fn bits(self) -> u32 {
        self.0
    }

    /// Reject write+execute combinations (W^X).
    pub const fn validate(self) -> Result<Self, KvError> {
        if self.0 & !(Self::READ.0 | Self::WRITE.0 | Self::EXEC.0) != 0 {
            return Err(KvError::InvalidArgument);
        }
        if self.0 & Self::WRITE.0 != 0 && self.0 & Self::EXEC.0 != 0 {
            return Err(KvError::InvalidArgument);
        }
        Ok(self)
    }
}

impl core::ops::BitOr for VmProtection {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

/// Mapping flags for `VM_MAP`.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct VmMapFlags(pub u32);

impl VmMapFlags {
    pub const NONE: Self = Self(0);
    /// Map at a fixed address.
    pub const FIXED: Self = Self(1 << 0);
    /// Share the mapping with another handle/task.
    pub const SHARED: Self = Self(1 << 1);
    /// Reserve address space without backing pages yet.
    pub const RESERVE: Self = Self(1 << 2);
    /// Add a guard page after the region.
    pub const GUARD: Self = Self(1 << 3);
    /// Lazily allocate anonymous pages.
    pub const LAZY: Self = Self(1 << 4);
    /// All defined bits.
    pub const ALL: Self = Self(0x1f);

    pub const fn bits(self) -> u32 {
        self.0
    }

    pub const fn validate(self) -> Result<Self, KvError> {
        if self.0 & !Self::ALL.0 != 0 {
            return Err(KvError::InvalidArgument);
        }
        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wx_is_rejected() {
        assert_eq!(
            (VmProtection::READ | VmProtection::WRITE | VmProtection::EXEC).validate(),
            Err(KvError::InvalidArgument)
        );
        assert_eq!(
            (VmProtection::READ | VmProtection::EXEC).validate(),
            Ok(VmProtection::READ | VmProtection::EXEC)
        );
        assert_eq!(VmProtection(0x80).validate(), Err(KvError::InvalidArgument));
    }

    #[test]
    fn map_flags_are_closed() {
        assert_eq!(VmMapFlags::ALL.validate(), Ok(VmMapFlags::ALL));
        assert_eq!(VmMapFlags(0x100).validate(), Err(KvError::InvalidArgument));
    }
}
