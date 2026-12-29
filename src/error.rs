//! Neutral Kavrion errors and KNA-1 status codes.
//!
//! Errors are semantic and versioned by discriminant (`code`). The value
//! returned across the KNA-1 boundary is a negative `i64` in a private range
//! that is deliberately disjoint from Linux `errno` values; the optional
//! `abi-linux` personality owns the translation to and from Linux `errno`.

macro_rules! define_errors {
    ($( $variant:ident = $code:expr => $name:literal ),* $(,)?) => {
        /// Semantic kernel error shared by core and services.
        #[repr(u16)]
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum KvError {
            $( $variant = $code, )*
        }

        impl KvError {
            /// Every known error, in code order (used by contract tests).
            pub const ALL: &'static [Self] = &[ $( Self::$variant, )* ];

            /// Stable numeric code (add-only ABI).
            pub const fn code(self) -> u16 {
                self as u16
            }

            /// Stable textual name.
            pub const fn name(self) -> &'static str {
                match self {
                    $( Self::$variant => $name, )*
                }
            }

            /// Decode a numeric code.
            pub const fn from_code(code: u16) -> Option<Self> {
                match code {
                    $( $code => Some(Self::$variant), )*
                    _ => None,
                }
            }
        }
    };
}

define_errors! {
    NotPermitted = 1 => "not-permitted",
    PermissionDenied = 2 => "permission-denied",
    NotFound = 3 => "not-found",
    AlreadyExists = 4 => "already-exists",
    Interrupted = 5 => "interrupted",
    Io = 6 => "io",
    Corrupted = 7 => "corrupted",
    BadHandle = 8 => "bad-handle",
    NoMemory = 9 => "no-memory",
    InvalidArgument = 10 => "invalid-argument",
    Busy = 11 => "busy",
    WouldBlock = 12 => "would-block",
    Timeout = 13 => "timeout",
    NotSupported = 14 => "not-supported",
    OperationNotSupported = 15 => "operation-not-supported",
    Fault = 16 => "fault",
    NoSuchProcess = 17 => "no-such-process",
    NoChildren = 18 => "no-children",
    ExecFormatError = 19 => "exec-format-error",
    ArgumentListTooLong = 20 => "argument-list-too-long",
    NoSuchDeviceOrAddress = 21 => "no-such-device-or-address",
    DeviceNotFound = 22 => "device-not-found",
    NotADirectory = 23 => "not-a-directory",
    IsADirectory = 24 => "is-a-directory",
    NotATerminal = 25 => "not-a-terminal",
    TooManyOpenFiles = 26 => "too-many-open-files",
    FileTooLarge = 27 => "file-too-large",
    NoSpaceLeft = 28 => "no-space-left",
    NotSeekable = 29 => "not-seekable",
    ReadOnlyFilesystem = 30 => "read-only-filesystem",
    TooManyLinks = 31 => "too-many-links",
    NameTooLong = 32 => "name-too-long",
    DirectoryNotEmpty = 33 => "directory-not-empty",
    SymlinkLoop = 34 => "symlink-loop",
    NoMessage = 35 => "no-message",
    NoData = 36 => "no-data",
    RangeError = 37 => "range-error",
    ResourceDeadlock = 38 => "resource-deadlock",
    ProtocolError = 39 => "protocol-error",
    Overflow = 40 => "overflow",
    NotASocket = 41 => "not-a-socket",
    DestinationAddressRequired = 42 => "destination-address-required",
    MessageTooLong = 43 => "message-too-long",
    WrongProtocolType = 44 => "wrong-protocol-type",
    NoProtocolOption = 45 => "no-protocol-option",
    ProtocolNotSupported = 46 => "protocol-not-supported",
    SocketTypeNotSupported = 47 => "socket-type-not-supported",
    AddressFamilyNotSupported = 48 => "address-family-not-supported",
    AddressInUse = 49 => "address-in-use",
    AddressNotAvailable = 50 => "address-not-available",
    NetworkDown = 51 => "network-down",
    NetworkUnreachable = 52 => "network-unreachable",
    ConnectionReset = 53 => "connection-reset",
    NoBufferSpace = 54 => "no-buffer-space",
    AlreadyConnected = 55 => "already-connected",
    NotConnected = 56 => "not-connected",
    ConnectionRefused = 57 => "connection-refused",
    HostUnreachable = 58 => "host-unreachable",
    CrossDeviceLink = 59 => "cross-device-link",
    BrokenPipe = 60 => "broken-pipe",
}

impl KvError {
    /// Base added to every KNA-1 error code so status values never overlap
    /// with Linux `errno` numbers.
    pub const STATUS_ERROR_BASE: i64 = 0x1000_0000;

    /// KNA-1 status encoding: zero is success and errors are negative.
    pub const fn as_status(self) -> i64 {
        -(Self::STATUS_ERROR_BASE + self as i64)
    }

    /// Decode a KNA-1 status value.
    pub const fn from_status(status: i64) -> Option<Self> {
        if status == i64::MIN || status > -Self::STATUS_ERROR_BASE {
            return None;
        }
        let code = -status - Self::STATUS_ERROR_BASE;
        if code <= 0 || code > u16::MAX as i64 {
            return None;
        }
        Self::from_code(code as u16)
    }

    /// Whether a raw status value represents a success.
    pub const fn is_success(status: i64) -> bool {
        status >= 0
    }
}

impl core::fmt::Display for KvError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.name())
    }
}

/// Result type used across the neutral core and services.
pub type KvResult<T> = core::result::Result<T, KvError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_are_unique_and_roundtrip() {
        let mut seen = alloc::vec::Vec::new();
        for (index, error) in KvError::ALL.iter().copied().enumerate() {
            assert_eq!(error.code() as usize, index + 1);
            assert_eq!(KvError::from_code(error.code()), Some(error));
            assert_eq!(KvError::from_status(error.as_status()), Some(error));
            assert!(error.as_status() < 0);
            assert!(!KvError::is_success(error.as_status()));
            assert!(!seen.contains(&error.code()));
            seen.push(error.code());
        }
    }

    #[test]
    fn status_range_is_not_linux_errno() {
        for error in KvError::ALL.iter().copied() {
            let status = error.as_status();
            assert!(status < -KvError::STATUS_ERROR_BASE);
            assert!(status.is_negative());
        }
        assert_eq!(KvError::from_status(0), None);
        assert_eq!(KvError::from_status(-1), None);
        assert_eq!(KvError::from_status(i64::MIN), None);
        assert!(KvError::is_success(0));
        assert!(KvError::is_success(42));
    }
}
