//! Neutral IPC channel and event-queue contracts.
//!
//! Channels have bounded queues and carry inline bytes plus transferable
//! handles. Event queues provide deadline-based waits without POSIX signals.

use crate::handle::Handle;
use crate::types::{NSEC_PER_SEC, NSEC_PER_SEC_U64, Timespec};
use crate::{KvError, KvResult};

/// Kind of message carried by a channel.
#[repr(u16)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MessageKind {
    /// Inline byte payload.
    Data = 1,
    /// Request to invoke a service endpoint.
    Request = 2,
    /// Reply correlated with a request identifier.
    Reply = 3,
    /// Control/close notification.
    Control = 4,
}

/// Message header preceding inline bytes and transferred handles.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MessageHeader {
    /// Total inline payload length in bytes.
    pub payload_len: u32,
    /// Header contract version.
    pub version: u16,
    /// [`MessageKind`] discriminant.
    pub kind: u16,
    /// Message flags (reserved, must be zero in KNA-1.0).
    pub flags: u32,
    /// Number of handles trailing the payload.
    pub handle_count: u16,
    /// Reserved padding; must be zero.
    pub reserved: u16,
}

impl MessageHeader {
    /// Largest inline payload accepted in one message.
    pub const MAX_PAYLOAD: u32 = 64 * 1024;
    /// Largest number of handles transferred in one message.
    pub const MAX_HANDLES: u16 = 16;

    /// Build a validated data message header.
    pub const fn data(payload_len: u32, handle_count: u16) -> Result<Self, crate::KvError> {
        if payload_len > Self::MAX_PAYLOAD || handle_count > Self::MAX_HANDLES {
            return Err(crate::KvError::InvalidArgument);
        }
        Ok(Self {
            payload_len,
            version: 1,
            kind: MessageKind::Data as u16,
            flags: 0,
            handle_count,
            reserved: 0,
        })
    }
}

/// Bounded capacity configuration for a channel endpoint.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChannelLimits {
    /// Maximum queued messages.
    pub max_messages: u16,
    /// Maximum queued payload bytes.
    pub max_bytes: u32,
}

impl ChannelLimits {
    /// Default limits used when `CHANNEL_CREATE` passes zero.
    pub const DEFAULT: Self = Self {
        max_messages: 64,
        max_bytes: 256 * 1024,
    };
}

/// Flags accepted by `CHANNEL_SEND` / `CHANNEL_RECV`.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct ChannelFlags(pub u32);

impl ChannelFlags {
    pub const NONE: Self = Self(0);
    /// Do not block when the queue is full/empty.
    pub const NONBLOCK: Self = Self(1 << 0);
    /// Transfer handles attached to the message.
    pub const HANDLES: Self = Self(1 << 1);
    /// Close the sending/receiving endpoint after this operation.
    pub const CLOSE: Self = Self(1 << 2);
    pub const ALL: Self = Self(0x7);

    pub const fn bits(self) -> u32 {
        self.0
    }
}

impl core::ops::BitOr for ChannelFlags {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

/// Bundle of message metadata, payload and transferred handles.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Message {
    pub header: MessageHeader,
    pub payload: alloc::vec::Vec<u8>,
    pub handles: alloc::vec::Vec<Handle>,
}

/// Event bits reported by `EVENT_WAIT`.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct EventMask(pub u64);

impl EventMask {
    pub const NONE: Self = Self(0);
    /// Handle became readable.
    pub const READABLE: Self = Self(1 << 0);
    /// Handle became writable.
    pub const WRITABLE: Self = Self(1 << 1);
    /// Peer closed or object was destroyed.
    pub const CLOSED: Self = Self(1 << 2);
    /// Timer expired.
    pub const TIMER: Self = Self(1 << 3);
    /// Child task exited.
    pub const CHILD_EXIT: Self = Self(1 << 4);
    /// Custom service notification.
    pub const NOTIFY: Self = Self(1 << 5);
    /// All defined bits.
    pub const ALL: Self = Self(0x3f);

    pub const fn bits(self) -> u64 {
        self.0
    }

    pub const fn contains(self, other: Self) -> bool {
        (self.0 & other.0) == other.0
    }
}

impl core::ops::BitOr for EventMask {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

impl core::ops::BitAnd for EventMask {
    type Output = Self;
    fn bitand(self, rhs: Self) -> Self {
        Self(self.0 & rhs.0)
    }
}

/// Monotonic deadline in nanoseconds; zero means no deadline.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct Deadline(pub u64);

impl Deadline {
    /// Wait indefinitely.
    pub const NONE: Self = Self(0);
    /// Immediate poll.
    pub const IMMEDIATE: Self = Self(1);

    pub const fn from_nanos(nanos: u64) -> Self {
        Self(nanos)
    }

    pub const fn is_none(self) -> bool {
        self.0 == 0
    }
}

/// One readiness entry returned by an event wait.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct EventRecord {
    pub handle: Handle,
    pub events: EventMask,
    pub reserved: u32,
}

/// Maximum queued messages per channel direction in the bounded hub.
pub const MAX_MESSAGES_PER_QUEUE: u16 = 4;
/// Maximum payload bytes in one bounded hub message.
pub const MAX_MESSAGE_BYTES: usize = 256;
/// Maximum queued payload bytes per channel direction in the bounded hub.
pub const MAX_QUEUE_BYTES: u32 = (MAX_MESSAGES_PER_QUEUE as u32) * (MAX_MESSAGE_BYTES as u32);

/// One copied bounded channel message.
#[derive(Clone, Copy)]
pub struct HubMessage {
    bytes: [u8; MAX_MESSAGE_BYTES],
    len: u16,
}

impl HubMessage {
    pub(crate) const EMPTY: Self = Self {
        bytes: [0; MAX_MESSAGE_BYTES],
        len: 0,
    };

    /// Payload length in bytes.
    pub fn len(&self) -> usize {
        usize::from(self.len)
    }

    /// Whether the payload is empty.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Queued payload bytes.
    pub fn bytes(&self) -> &[u8] {
        &self.bytes[..usize::from(self.len)]
    }
}

#[derive(Clone, Copy)]
pub(crate) struct MessageQueue {
    pub(crate) slots: [HubMessage; MAX_MESSAGES_PER_QUEUE as usize],
    pub(crate) head: u8,
    pub(crate) len: u8,
    pub(crate) bytes: u32,
}

impl MessageQueue {
    pub(crate) const EMPTY: Self = Self {
        slots: [HubMessage::EMPTY; MAX_MESSAGES_PER_QUEUE as usize],
        head: 0,
        len: 0,
        bytes: 0,
    };

    pub(crate) fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub(crate) fn front_len(&self) -> Option<usize> {
        if self.len == 0 {
            return None;
        }
        Some(self.slots[usize::from(self.head)].len())
    }

    pub(crate) fn can_push(&self, max_messages: u8, max_bytes: u32, message_len: usize) -> bool {
        self.len < max_messages
            && self
                .bytes
                .checked_add(message_len as u32)
                .is_some_and(|total| total <= max_bytes)
    }

    pub(crate) fn push(&mut self, bytes: &[u8]) -> bool {
        if bytes.len() > MAX_MESSAGE_BYTES {
            return false;
        }
        let count = usize::from(MAX_MESSAGES_PER_QUEUE);
        let index = (usize::from(self.head) + usize::from(self.len)) % count;
        let slot = &mut self.slots[index];
        slot.bytes[..bytes.len()].copy_from_slice(bytes);
        slot.len = bytes.len() as u16;
        self.len += 1;
        self.bytes = self.bytes.saturating_add(bytes.len() as u32);
        true
    }

    pub(crate) fn pop(&mut self) -> Option<HubMessage> {
        if self.len == 0 {
            return None;
        }
        let count = usize::from(MAX_MESSAGES_PER_QUEUE);
        let index = usize::from(self.head);
        let slot = self.slots[index];
        self.head = ((index + 1) % count) as u8;
        self.len -= 1;
        self.bytes = self.bytes.saturating_sub(u32::from(slot.len));
        Some(slot)
    }
}

#[derive(Clone, Copy)]
pub(crate) struct ChannelState {
    pub(crate) active: bool,
    pub(crate) open: u8,
    pub(crate) max_messages: u8,
    pub(crate) max_bytes: u32,
    pub(crate) endpoint_refs: [u8; 2],
    pub(crate) a_to_b: MessageQueue,
    pub(crate) b_to_a: MessageQueue,
}

impl ChannelState {
    pub(crate) const EMPTY: Self = Self {
        active: false,
        open: 0,
        max_messages: 0,
        max_bytes: 0,
        endpoint_refs: [0, 0],
        a_to_b: MessageQueue::EMPTY,
        b_to_a: MessageQueue::EMPTY,
    };

    pub(crate) fn side_open(&self, side: u8) -> bool {
        self.open & (1 << side) != 0
    }

    pub(crate) fn queue_to(&mut self, side: u8) -> &mut MessageQueue {
        if side == 0 {
            &mut self.a_to_b
        } else {
            &mut self.b_to_a
        }
    }

    pub(crate) fn queue_from(&mut self, side: u8) -> &mut MessageQueue {
        if side == 0 {
            &mut self.b_to_a
        } else {
            &mut self.a_to_b
        }
    }
}

/// Version of [`TimerSpec`].
pub const TIMER_SPEC_VERSION: u16 = 1;

/// Arming flags for a native timer handle.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct TimerFlags(pub u16);

impl TimerFlags {
    pub const NONE: Self = Self(0);
    /// `deadline` is an absolute monotonic clock value instead of a delay.
    pub const ABSOLUTE: Self = Self(1 << 0);
    /// Fire on the next readiness check regardless of `deadline`.
    pub const IMMEDIATE: Self = Self(1 << 1);
    /// All defined bits.
    pub const ALL: Self = Self(0x3);

    pub const fn bits(self) -> u16 {
        self.0
    }

    pub const fn contains(self, other: Self) -> bool {
        (self.0 & other.0) == other.0
    }
}

/// Neutral one-shot or periodic timer configuration for `TIMER_SET`.
///
/// A completely zero `deadline`, `interval` and `flags` (with the current
/// `version`) disarms the timer. `interval` zero selects a one-shot timer.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimerSpec {
    pub version: u16,
    pub flags: TimerFlags,
    pub reserved: u32,
    pub deadline: Timespec,
    pub interval: Timespec,
}

impl Default for TimerSpec {
    fn default() -> Self {
        Self::DISARM
    }
}

impl TimerSpec {
    /// Disarmed configuration.
    pub const DISARM: Self = Self {
        version: TIMER_SPEC_VERSION,
        flags: TimerFlags::NONE,
        reserved: 0,
        deadline: Timespec::ZERO,
        interval: Timespec::ZERO,
    };

    /// Build a validated timer configuration value.
    pub const fn new(deadline: Timespec, interval: Timespec, flags: TimerFlags) -> Self {
        Self {
            version: TIMER_SPEC_VERSION,
            flags,
            reserved: 0,
            deadline,
            interval,
        }
    }

    /// Whether this spec disarms the timer.
    pub const fn is_disarm(self) -> bool {
        self.flags.0 == 0
            && self.deadline.tv_sec == 0
            && self.deadline.tv_nsec == 0
            && self.interval.tv_sec == 0
            && self.interval.tv_nsec == 0
    }

    /// Validate version, flags, reserved field and both timespecs.
    pub fn validate(self) -> KvResult<()> {
        if self.version != TIMER_SPEC_VERSION
            || self.flags.bits() & !TimerFlags::ALL.bits() != 0
            || self.reserved != 0
        {
            return Err(KvError::InvalidArgument);
        }
        if self.is_disarm() {
            return Ok(());
        }
        if self.flags.contains(TimerFlags::ABSOLUTE) && self.flags.contains(TimerFlags::IMMEDIATE) {
            return Err(KvError::InvalidArgument);
        }
        let _ = timespec_to_nanos(self.deadline)?;
        let _ = timespec_to_nanos(self.interval)?;
        if self.flags.0 == 0 && self.deadline == Timespec::ZERO && self.interval != Timespec::ZERO {
            return Err(KvError::InvalidArgument);
        }
        Ok(())
    }

    /// Relative or absolute deadline in nanoseconds.
    pub fn deadline_nanos(self) -> KvResult<u64> {
        timespec_to_nanos(self.deadline)
    }

    /// Periodic interval in nanoseconds (zero means one-shot).
    pub fn interval_nanos(self) -> KvResult<u64> {
        timespec_to_nanos(self.interval)
    }
}

/// Convert a non-negative `Timespec` to nanoseconds with overflow checks.
pub fn timespec_to_nanos(timespec: Timespec) -> KvResult<u64> {
    if timespec.tv_sec < 0 || timespec.tv_nsec < 0 || timespec.tv_nsec >= NSEC_PER_SEC {
        return Err(KvError::InvalidArgument);
    }
    let seconds = u64::try_from(timespec.tv_sec).map_err(|_| KvError::InvalidArgument)?;
    let nanos = u64::try_from(timespec.tv_nsec).map_err(|_| KvError::InvalidArgument)?;
    seconds
        .checked_mul(NSEC_PER_SEC_U64)
        .and_then(|base| base.checked_add(nanos))
        .ok_or(KvError::InvalidArgument)
}

/// Bounded timer state used by the handle hub.
#[derive(Clone, Copy)]
pub(crate) struct TimerState {
    pub(crate) active: bool,
    pub(crate) armed: bool,
    pub(crate) pending: bool,
    pub(crate) deadline_ns: u64,
    pub(crate) interval_ns: u64,
}

impl TimerState {
    pub(crate) const EMPTY: Self = Self {
        active: false,
        armed: false,
        pending: false,
        deadline_ns: 0,
        interval_ns: 0,
    };

    pub(crate) fn reset(&mut self) {
        *self = Self {
            active: true,
            ..Self::EMPTY
        };
    }

    pub(crate) fn arm(&mut self, deadline_ns: u64, interval_ns: u64) {
        self.armed = true;
        self.pending = false;
        self.deadline_ns = deadline_ns;
        self.interval_ns = interval_ns;
    }

    pub(crate) fn disarm(&mut self) {
        self.armed = false;
        self.pending = false;
        self.deadline_ns = 0;
        self.interval_ns = 0;
    }

    pub(crate) fn poll(&mut self, now_ns: u64) {
        if !self.active || !self.armed || now_ns < self.deadline_ns {
            return;
        }
        self.pending = true;
        if self.interval_ns == 0 {
            self.armed = false;
            return;
        }
        let behind = now_ns.saturating_sub(self.deadline_ns);
        let steps = behind / self.interval_ns + 1;
        self.deadline_ns = self
            .deadline_ns
            .saturating_add(self.interval_ns.saturating_mul(steps));
        if self.deadline_ns <= now_ns {
            self.deadline_ns = now_ns.saturating_add(self.interval_ns);
        }
    }
}

/// Result of closing one handle when a kernel-side resource must be released.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ClosedTarget {
    /// No external resource must be released.
    #[default]
    None,
    /// A channel endpoint was closed.
    Channel,
    /// The last handle referencing an internal file descriptor was closed.
    Fd { slot: u16, fd: u16 },
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::KvError;
    use crate::handle::Rights;
    use crate::types::Timespec;

    #[test]
    fn message_header_is_bounded() {
        assert_eq!(core::mem::size_of::<MessageHeader>(), 16);
        assert_eq!(core::mem::offset_of!(MessageHeader, payload_len), 0);
        assert_eq!(core::mem::offset_of!(MessageHeader, flags), 8);
        assert!(MessageHeader::data(64, 1).is_ok());
        assert_eq!(
            MessageHeader::data(MessageHeader::MAX_PAYLOAD + 1, 0),
            Err(crate::KvError::InvalidArgument)
        );
        assert_eq!(
            MessageHeader::data(0, MessageHeader::MAX_HANDLES + 1),
            Err(crate::KvError::InvalidArgument)
        );
    }

    #[test]
    fn event_and_deadline_contract() {
        assert!(Deadline::NONE.is_none());
        assert!(!Deadline::IMMEDIATE.is_none());
        assert_eq!(EventMask::ALL.0, 0x3f);
        assert!(EventMask::ALL.contains(EventMask::READABLE | EventMask::CLOSED));
        assert_eq!(
            (EventMask::READABLE | EventMask::CLOSED) & EventMask::CLOSED,
            EventMask::CLOSED
        );
        assert_eq!(ChannelFlags::ALL.0, 0x7);
        assert_eq!((ChannelFlags::NONBLOCK | ChannelFlags::CLOSE).bits(), 0x5);
        assert_eq!(core::mem::size_of::<ChannelLimits>(), 8);
        assert_eq!(core::mem::offset_of!(ChannelLimits, max_bytes), 4);
        assert_eq!(core::mem::size_of::<EventRecord>(), 24);
        assert_eq!(core::mem::offset_of!(EventRecord, handle), 0);
        assert_eq!(core::mem::offset_of!(EventRecord, events), 8);
        assert_eq!(core::mem::offset_of!(EventRecord, reserved), 16);
    }

    #[test]
    fn timer_spec_layout_and_validation() {
        assert_eq!(core::mem::size_of::<TimerSpec>(), 40);
        assert_eq!(core::mem::offset_of!(TimerSpec, version), 0);
        assert_eq!(core::mem::offset_of!(TimerSpec, flags), 2);
        assert_eq!(core::mem::offset_of!(TimerSpec, reserved), 4);
        assert_eq!(core::mem::offset_of!(TimerSpec, deadline), 8);
        assert_eq!(core::mem::offset_of!(TimerSpec, interval), 24);
        assert_eq!(TimerFlags::ALL.bits(), 3);
        assert_eq!(TIMER_SPEC_VERSION, 1);
        assert!(TimerSpec::DISARM.is_disarm());
        assert_eq!(TimerSpec::DISARM.validate(), Ok(()));
        assert_eq!(
            timespec_to_nanos(Timespec::new(1, 500_000_000)),
            Ok(1_500_000_000)
        );
        assert_eq!(
            timespec_to_nanos(Timespec::new(-1, 0)),
            Err(KvError::InvalidArgument)
        );
        assert_eq!(
            timespec_to_nanos(Timespec::new(0, NSEC_PER_SEC)),
            Err(KvError::InvalidArgument)
        );
        assert_eq!(
            timespec_to_nanos(Timespec::new(i64::MAX, 0)),
            Err(KvError::InvalidArgument)
        );
        let relative = TimerSpec::new(Timespec::new(0, 10), Timespec::new(0, 0), TimerFlags::NONE);
        assert_eq!(relative.validate(), Ok(()));
        assert_eq!(relative.deadline_nanos(), Ok(10));
        let immediate = TimerSpec::new(Timespec::ZERO, Timespec::new(1, 0), TimerFlags::IMMEDIATE);
        assert_eq!(immediate.validate(), Ok(()));
        assert_eq!(immediate.interval_nanos(), Ok(1_000_000_000));
        let mut bad = relative;
        bad.version = 2;
        assert_eq!(bad.validate(), Err(KvError::InvalidArgument));
        let mut bad = relative;
        bad.reserved = 1;
        assert_eq!(bad.validate(), Err(KvError::InvalidArgument));
        let mut bad = relative;
        bad.flags = TimerFlags(0x80);
        assert_eq!(bad.validate(), Err(KvError::InvalidArgument));
        let bad = TimerSpec::new(Timespec::ZERO, Timespec::new(1, 0), TimerFlags::NONE);
        assert_eq!(bad.validate(), Err(KvError::InvalidArgument));
        let bad = TimerSpec::new(Timespec::new(1, 0), Timespec::ZERO, TimerFlags(0x3));
        assert_eq!(bad.validate(), Err(KvError::InvalidArgument));
    }

    #[test]
    fn hub_timer_state_machine() {
        use crate::handle::Handle;
        use crate::ipc_hub::IpcHub;
        const OWNER: u64 = 21;
        let mut hub = IpcHub::new();
        let timer = hub.create_timer(OWNER).unwrap();
        assert_eq!(
            hub.info(OWNER, timer).unwrap().kind,
            crate::ObjectKind::Timer as u16
        );
        let dup = hub
            .dup(OWNER, timer, Rights::READ | Rights::WRITE | Rights::WAIT)
            .unwrap();
        let spec = TimerSpec::new(Timespec::new(0, 100), Timespec::ZERO, TimerFlags::NONE);
        hub.timer_set(OWNER, timer, spec, 1_000).unwrap();
        assert_eq!(
            hub.ready_events_at(OWNER, timer, EventMask::TIMER, 1_099),
            Ok(None)
        );
        let record = hub
            .ready_events_at(OWNER, timer, EventMask::TIMER, 1_100)
            .unwrap()
            .expect("timer event");
        assert_eq!(record.handle, timer);
        assert_eq!(record.events, EventMask::TIMER);
        assert_eq!(
            hub.ready_events_at(OWNER, timer, EventMask::TIMER, 1_200),
            Ok(None)
        );
        // Dup aliases share the timer state.
        hub.timer_set(OWNER, dup, TimerSpec::DISARM, 1_200).unwrap();
        assert_eq!(
            hub.ready_events_at(OWNER, timer, EventMask::TIMER, 1_300),
            Ok(None)
        );
        // Periodic timer rearms and reports once per period.
        let periodic = TimerSpec::new(
            Timespec::new(0, 50),
            Timespec::new(0, 100),
            TimerFlags::NONE,
        );
        hub.timer_set(OWNER, timer, periodic, 2_000).unwrap();
        let _ = hub
            .ready_events_at(OWNER, timer, EventMask::TIMER, 2_050)
            .unwrap();
        assert_eq!(
            hub.ready_events_at(OWNER, timer, EventMask::TIMER, 2_100),
            Ok(None)
        );
        let _ = hub
            .ready_events_at(OWNER, timer, EventMask::TIMER, 2_150)
            .unwrap();
        // Immediate deadline.
        let immediate = TimerSpec::new(Timespec::ZERO, Timespec::ZERO, TimerFlags::IMMEDIATE);
        hub.timer_set(OWNER, timer, immediate, 5_000).unwrap();
        let record = hub
            .ready_events_at(OWNER, timer, EventMask::TIMER, 5_000)
            .unwrap()
            .expect("immediate");
        assert_eq!(record.events, EventMask::TIMER);
        // Absolute past deadline fires immediately.
        let past = TimerSpec::new(Timespec::new(1, 0), Timespec::ZERO, TimerFlags::ABSOLUTE);
        hub.timer_set(OWNER, timer, past, 2_000_000_000).unwrap();
        assert!(
            hub.ready_events_at(OWNER, timer, EventMask::TIMER, 2_000_000_000)
                .unwrap()
                .is_some()
        );
        assert_eq!(
            hub.timer_set(OWNER, Handle::from_raw(0), TimerSpec::DISARM, 0),
            Err(KvError::BadHandle)
        );
        hub.close(OWNER, dup).unwrap();
        hub.close(OWNER, timer).unwrap();
        assert_eq!(hub.info(OWNER, timer), Err(KvError::BadHandle));
    }
}
