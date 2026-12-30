//! Neutral capability numbers and masks (KNA-1 contract).
//!
//! Capabilities are explicit, attenuable authority bits stored in process
//! credentials and checked by VFS and IPC services.
//!
//! KNA-1 fixes the capability numbers `0..=40` as stable contract values:
//! they are deliberately compatible with the Linux x86_64 `CAP_*` names and
//! numbers (`CHOWN=0` through `CHECKPOINT_RESTORE=40`). This compatibility is
//! an explicit KNA-1 guarantee, not an implicit layout assumption: the
//! optional `abi-linux` personality still translates its Linux capability
//! numbers and masks through explicit tables (`caps::linux_cap_to_neutral`,
//! `caps::neutral_to_linux`, `caps::linux_mask_to_neutral_mask` and
//! `caps::neutral_mask_to_linux_mask`).
//!
//! Bit `n` of a mask represents capability number `n`; bits above [`LAST_CAP`]
//! are outside the contract and [`attenuate`] truncates them.

/// Highest capability number known by the neutral core (KNA-1 value 40).
pub const LAST_CAP: u32 = 40;

/// Own files and change ownership checks.
pub const CHOWN: u32 = 0;
/// Bypass discretionary read/write/execute checks.
pub const DAC_OVERRIDE: u32 = 1;
/// Bypass directory read/search checks.
pub const DAC_READ_SEARCH: u32 = 2;
/// Bypass file ownership checks.
pub const FOWNER: u32 = 3;
/// Preserve set-id bits on file changes.
pub const FSETID: u32 = 4;
/// Signal arbitrary processes.
pub const KILL: u32 = 5;
/// Change group IDs.
pub const SETGID: u32 = 6;
/// Change user IDs.
pub const SETUID: u32 = 7;
/// Grant capabilities to other processes.
pub const SETPCAP: u32 = 8;
/// Set immutable/append-only inode flags.
pub const IMMUTABLE: u32 = 9;
/// Bind privileged network ports.
pub const NET_BIND_SERVICE: u32 = 10;
/// Send/receive broadcast traffic.
pub const NET_BROADCAST: u32 = 11;
/// Configure interfaces, routes and firewalls.
pub const NET_ADMIN: u32 = 12;
/// Use raw packet sockets.
pub const NET_RAW: u32 = 13;
/// Lock memory and use huge pages.
pub const IPC_LOCK: u32 = 14;
/// Bypass IPC ownership checks.
pub const IPC_OWNER: u32 = 15;
/// Load kernel modules.
pub const SYS_MODULE: u32 = 16;
/// Raw I/O port and device access.
pub const SYS_RAWIO: u32 = 17;
/// Change filesystem root.
pub const SYS_CHROOT: u32 = 18;
/// Trace arbitrary processes.
pub const SYS_PTRACE: u32 = 19;
/// Configure process accounting.
pub const SYS_PACCT: u32 = 20;
/// Broad administrative operations.
pub const SYS_ADMIN: u32 = 21;
/// Reboot and load kernel images.
pub const SYS_BOOT: u32 = 22;
/// Adjust scheduling priority and CPU affinity.
pub const SYS_NICE: u32 = 23;
/// Exceed resource limits and quotas.
pub const SYS_RESOURCE: u32 = 24;
/// Set the system clock.
pub const SYS_TIME: u32 = 25;
/// Configure terminal devices.
pub const SYS_TTY_CONFIG: u32 = 26;
/// Create device nodes.
pub const MKNOD: u32 = 27;
/// Take file leases.
pub const LEASE: u32 = 28;
/// Write audit records.
pub const AUDIT_WRITE: u32 = 29;
/// Configure the audit subsystem.
pub const AUDIT_CONTROL: u32 = 30;
/// Set file capabilities.
pub const SETFCAP: u32 = 31;
/// Override mandatory access control policies.
pub const MAC_OVERRIDE: u32 = 32;
/// Configure mandatory access control.
pub const MAC_ADMIN: u32 = 33;
/// Read kernel logs.
pub const SYSLOG: u32 = 34;
/// Use wake-alarm timers.
pub const WAKE_ALARM: u32 = 35;
/// Block system suspend.
pub const BLOCK_SUSPEND: u32 = 36;
/// Read audit records.
pub const AUDIT_READ: u32 = 37;
/// Performance monitoring access.
pub const PERFMON: u32 = 38;
/// Restricted BPF operations.
pub const BPF: u32 = 39;
/// Checkpoint/restore operations.
pub const CHECKPOINT_RESTORE: u32 = 40;

/// Mask with every known capability bit set.
pub const ALL: u64 = (1u64 << (LAST_CAP + 1)) - 1;

/// Whether `mask` grants capability `cap`.
pub const fn has(mask: u64, cap: u32) -> bool {
    cap <= LAST_CAP && (mask & (1u64 << cap)) != 0
}

/// Attenuate a capability mask to the bits allowed by `parent`.
pub const fn attenuate(parent: u64, requested: u64) -> u64 {
    parent & requested & ALL
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masks_and_attenuation() {
        assert!(has(ALL, LAST_CAP));
        assert!(!has(1, DAC_OVERRIDE));
        assert!(has(1 << DAC_OVERRIDE, DAC_OVERRIDE));
        assert_eq!(attenuate(ALL, 1 << DAC_OVERRIDE), 1 << DAC_OVERRIDE);
        assert_eq!(attenuate(0, ALL), 0);
        assert_eq!(ALL.count_ones(), LAST_CAP + 1);
        assert!(!has(ALL, LAST_CAP + 1));
        assert!(!has(u64::MAX, u32::MAX));
        assert_eq!(attenuate(u64::MAX, u64::MAX), ALL);
    }

    #[test]
    fn kna1_capability_numbers_are_explicit_from_zero_to_last_cap() {
        assert_eq!(LAST_CAP, 40);
        let ordered = [
            CHOWN,
            DAC_OVERRIDE,
            DAC_READ_SEARCH,
            FOWNER,
            FSETID,
            KILL,
            SETGID,
            SETUID,
            SETPCAP,
            IMMUTABLE,
            NET_BIND_SERVICE,
            NET_BROADCAST,
            NET_ADMIN,
            NET_RAW,
            IPC_LOCK,
            IPC_OWNER,
            SYS_MODULE,
            SYS_RAWIO,
            SYS_CHROOT,
            SYS_PTRACE,
            SYS_PACCT,
            SYS_ADMIN,
            SYS_BOOT,
            SYS_NICE,
            SYS_RESOURCE,
            SYS_TIME,
            SYS_TTY_CONFIG,
            MKNOD,
            LEASE,
            AUDIT_WRITE,
            AUDIT_CONTROL,
            SETFCAP,
            MAC_OVERRIDE,
            MAC_ADMIN,
            SYSLOG,
            WAKE_ALARM,
            BLOCK_SUSPEND,
            AUDIT_READ,
            PERFMON,
            BPF,
            CHECKPOINT_RESTORE,
        ];
        assert_eq!(ordered.len(), LAST_CAP as usize + 1);
        let mut seen = 0u64;
        for (expected, actual) in ordered.iter().copied().enumerate() {
            let expected = expected as u32;
            assert_eq!(actual, expected, "KNA-1 capability value {expected}");
            let bit = 1u64 << actual;
            assert_eq!(seen & bit, 0, "duplicate capability value {actual}");
            seen |= bit;
            assert!(has(ALL, actual));
            assert!(has(u64::MAX, actual));
        }
        assert_eq!(seen, ALL);
        assert_eq!(ALL, (1u64 << (LAST_CAP + 1)) - 1);
        assert_eq!(ALL, 0x0000_01ff_ffff_ffff);
    }
}
