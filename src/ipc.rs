//! Neutral IPC channel and event-queue contracts.
//!
//! Channels have bounded queues and carry inline bytes plus transferable
//! handles. Event queues provide deadline-based waits without POSIX signals.

use crate::Handle;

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

#[cfg(test)]
mod tests {
    use super::*;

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
        assert_eq!(ChannelFlags::ALL.0, 0x7);
        assert_eq!(core::mem::size_of::<EventRecord>(), 24);
        assert_eq!(core::mem::offset_of!(EventRecord, handle), 0);
        assert_eq!(core::mem::offset_of!(EventRecord, events), 8);
        assert_eq!(core::mem::offset_of!(EventRecord, reserved), 16);
    }
}
