//! Neutral time types and clock selectors.
//!
//! The `abi-linux` personality re-exports these constants alongside its own
//! Linux-only timerfd flags.

pub use crate::types::{
    CLOCK_BOOTTIME, CLOCK_MONOTONIC, CLOCK_MONOTONIC_COARSE, CLOCK_MONOTONIC_RAW,
    CLOCK_PROCESS_CPUTIME_ID, CLOCK_REALTIME, CLOCK_REALTIME_COARSE, CLOCK_THREAD_CPUTIME_ID,
    Itimerspec, Itimerval, NSEC_PER_SEC, NSEC_PER_SEC_U64, Timeval, USEC_PER_SEC,
};
