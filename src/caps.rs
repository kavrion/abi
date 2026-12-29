//! Neutral capability numbers and masks.
//!
//! Capabilities are explicit, attenuable authority bits stored in process
//! credentials and checked by VFS and IPC services. The numeric assignment is
//! an internal core detail; the `abi-linux` personality maps the Linux
//! `CAP_*` names onto these bits.

/// Highest capability number known by the neutral core.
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
    }
}
