//! Neutral scalar types, time and credentials.
//!
//! Newtypes keep syscall arguments from being mixed up at compile time. The
//! layouts are architecture-independent (fixed-width fields); x86_64 and
//! aarch64 share the same KNA-1 contract.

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
/// `gid` its effective group ID. The fields are neutral internal state; the
/// Linux `ucred` structure is modelled by the `abi-linux` personality.
#[repr(C)]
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

/// Timestamp with microsecond precision.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Timeval {
    pub tv_sec: i64,
    pub tv_usec: i64,
}

impl Timeval {
    pub const ZERO: Self = Self {
        tv_sec: 0,
        tv_usec: 0,
    };

    pub const fn from_micros(micros: i64) -> Self {
        Self {
            tv_sec: micros.div_euclid(USEC_PER_SEC),
            tv_usec: micros.rem_euclid(USEC_PER_SEC),
        }
    }
}

/// Resource limit pair.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rlimit {
    pub rlim_cur: u64,
    pub rlim_max: u64,
}

/// Terminal attributes exchanged by the terminal ioctl service.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[allow(non_snake_case)]
pub struct Termios {
    pub c_iflag: u32,
    pub c_oflag: u32,
    pub c_cflag: u32,
    pub c_lflag: u32,
    pub c_line: u8,
    pub c_cc: [u8; 19],
}

/// Terminal window size.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WinSize {
    pub ws_row: u16,
    pub ws_col: u16,
    pub ws_xpixel: u16,
    pub ws_ypixel: u16,
}

/// `struct itimerval` for interval timers (seconds and microseconds).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Itimerval {
    pub it_interval: Timeval,
    pub it_value: Timeval,
}

/// Timer specification for POSIX timers and timerfd (seconds and nanoseconds).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Itimerspec {
    pub it_interval: Timespec,
    pub it_value: Timespec,
}

/// Seek reference points shared by the VFS and native file handles.
pub mod seek {
    pub const SET: i32 = 0;
    pub const CUR: i32 = 1;
    pub const END: i32 = 2;
    pub const DATA: i32 = 3;
    pub const HOLE: i32 = 4;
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
    fn timespec_and_credentials_layouts() {
        assert_eq!(size_of::<Timespec>(), 16);
        assert_eq!(core::mem::offset_of!(Timespec, tv_sec), 0);
        assert_eq!(core::mem::offset_of!(Timespec, tv_nsec), 8);
        assert_eq!(Timespec::from_nanos(1_500_000_001).tv_sec, 1);
        assert_eq!(Timespec::from_nanos(1_500_000_001).tv_nsec, 500_000_001);
        assert_eq!(Timespec::ZERO.as_nanos(), 0);
        assert_eq!(size_of::<PeerCredentials>(), 12);
        assert_eq!(core::mem::offset_of!(PeerCredentials, pid), 0);
        assert_eq!(core::mem::offset_of!(PeerCredentials, uid), 4);
        assert_eq!(core::mem::offset_of!(PeerCredentials, gid), 8);
    }

    #[test]
    fn neutral_struct_layouts_and_clock_constants() {
        use core::mem::{align_of, offset_of, size_of};

        assert_eq!(USEC_PER_SEC, 1_000_000);
        assert_eq!(CLOCK_REALTIME, 0);
        assert_eq!(CLOCK_MONOTONIC, 1);
        assert_eq!(CLOCK_BOOTTIME, 7);
        assert_eq!(size_of::<Timeval>(), 16);
        assert_eq!(offset_of!(Timeval, tv_usec), 8);
        assert_eq!(Timeval::from_micros(1_500_001).tv_sec, 1);
        assert_eq!(size_of::<Rlimit>(), 16);
        assert_eq!(size_of::<Termios>(), 36);
        assert_eq!(align_of::<Termios>(), 4);
        assert_eq!(offset_of!(Termios, c_cc), 17);
        assert_eq!(size_of::<WinSize>(), 8);
        assert_eq!(size_of::<Itimerval>(), 32);
        assert_eq!(size_of::<Itimerspec>(), 32);
    }
}
