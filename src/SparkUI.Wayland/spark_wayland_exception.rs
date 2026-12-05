//! The errors of the Wayland backend (the port of the exception classes of
//! the reference, which form a hierarchy: a poll, a network and a protocol
//! error are Wayland errors; a flush and a read error are network errors).

use std::fmt;

/// A failure of the Wayland backend. The reference throws it; here it is
/// the error value of the calls that can fail, and the payload of the panic
/// that takes the place of an exception nobody catches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SparkWaylandError {
    kind: SparkWaylandErrorKind,
    message: String,
    inner: Option<String>,
}

/// The name of [`SparkWaylandError`] before 0.5.
#[deprecated(since = "0.5.0", note = "use `SparkWaylandError`")]
pub type SparkWaylandException = SparkWaylandError;

/// Which class of the reference an error is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SparkWaylandErrorKind {
    /// The base class.
    General,
    /// `poll` failed.
    Poll,
    /// The base class of the errors of the socket.
    Network,
    /// The requests could not be written to the socket.
    Flush,
    /// The events could not be read from the socket.
    Read,
    /// The compositor reported a protocol error.
    ProtocolError {
        error_code: u32,
        error_message: Option<String>,
    },
}

/// The name of [`SparkWaylandErrorKind`] before 0.5.
#[deprecated(since = "0.5.0", note = "use `SparkWaylandErrorKind`")]
pub type SparkWaylandExceptionKind = SparkWaylandErrorKind;

impl SparkWaylandError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            kind: SparkWaylandErrorKind::General,
            message: message.into(),
            inner: None,
        }
    }

    /// An error with the error that caused it.
    pub fn with_inner(message: impl Into<String>, inner: impl fmt::Display) -> Self {
        Self {
            kind: SparkWaylandErrorKind::General,
            message: message.into(),
            inner: Some(inner.to_string()),
        }
    }

    fn of_kind(kind: SparkWaylandErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
            inner: None,
        }
    }

    /// `poll` failed (`SparkWaylandErrorKind::Poll`).
    pub fn poll() -> Self {
        Self::of_kind(SparkWaylandErrorKind::Poll, "poll failed")
    }

    /// An error of the socket (`SparkWaylandErrorKind::Network`).
    pub fn network(message: impl Into<String>) -> Self {
        Self::of_kind(SparkWaylandErrorKind::Network, message)
    }

    /// The requests could not be written to the socket (`SparkWaylandErrorKind::Flush`).
    pub fn flush(message: impl Into<String>) -> Self {
        Self::of_kind(SparkWaylandErrorKind::Flush, message)
    }

    /// [`flush`](Self::flush) for an error number of the C library.
    pub fn flush_errno(errno: i32) -> Self {
        Self::flush(format!("wl_display_flush failed, errno: {errno}"))
    }

    /// The events could not be read from the socket (`SparkWaylandErrorKind::Read`).
    pub fn read(message: impl Into<String>) -> Self {
        Self::of_kind(SparkWaylandErrorKind::Read, message)
    }

    /// [`read`](Self::read) for an error number of the C library.
    pub fn read_errno(errno: i32) -> Self {
        Self::read(format!("wl_display_read_events failed, errno: {errno}"))
    }

    /// The compositor reported a protocol error (`SparkWaylandErrorKind::ProtocolError`), with
    /// no code.
    pub fn protocol_error() -> Self {
        Self::of_kind(
            SparkWaylandErrorKind::ProtocolError {
                error_code: 0,
                error_message: None,
            },
            "protocol error",
        )
    }

    /// The protocol error with the code and the message of the compositor.
    pub fn protocol_error_with_code(error_code: u32, error_message: impl Into<String>) -> Self {
        let error_message = error_message.into();
        Self::of_kind(
            SparkWaylandErrorKind::ProtocolError {
                error_code,
                error_message: Some(error_message.clone()),
            },
            format!("protocol error: {error_code} {error_message}"),
        )
    }

    pub fn kind(&self) -> &SparkWaylandErrorKind {
        &self.kind
    }

    pub fn message(&self) -> &str {
        &self.message
    }

    /// The message of the error that caused this one.
    pub fn inner(&self) -> Option<&str> {
        self.inner.as_deref()
    }

    /// Whether the error is of the network classes (`SparkWaylandNetworkException` and the two
    /// derived from it).
    pub fn is_network(&self) -> bool {
        matches!(
            self.kind,
            SparkWaylandErrorKind::Network
                | SparkWaylandErrorKind::Flush
                | SparkWaylandErrorKind::Read
        )
    }

    /// Fails with this error.
    pub fn throw(self) -> ! {
        panic!("{self}")
    }
}

impl fmt::Display for SparkWaylandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)?;
        if let Some(inner) = &self.inner {
            write!(f, " ---> {inner}")?;
        }
        Ok(())
    }
}

impl std::error::Error for SparkWaylandError {}

// The factories of the derived classes of the reference, before 0.5.1: each is a unit struct
// whose `new` gives the one error type. The constructors of `SparkWaylandError` replace them
// (#423, C3); they are removed after 0.5 with the other deprecated forms.

/// `poll` failed.
#[deprecated(since = "0.5.1", note = "use `SparkWaylandError::poll`")]
pub struct SparkWaylandPollException;

#[allow(deprecated)]
impl SparkWaylandPollException {
    #[allow(clippy::new_ret_no_self)]
    pub fn new() -> SparkWaylandError {
        SparkWaylandError::poll()
    }
}

/// An error of the socket.
#[deprecated(since = "0.5.1", note = "use `SparkWaylandError::network`")]
pub struct SparkWaylandNetworkException;

#[allow(deprecated)]
impl SparkWaylandNetworkException {
    #[allow(clippy::new_ret_no_self)]
    pub fn new(message: impl Into<String>) -> SparkWaylandError {
        SparkWaylandError::network(message)
    }
}

/// The requests could not be written to the socket.
#[deprecated(
    since = "0.5.1",
    note = "use `SparkWaylandError::flush` and `SparkWaylandError::flush_errno`"
)]
pub struct SparkWaylandFlushException;

#[allow(deprecated)]
impl SparkWaylandFlushException {
    #[allow(clippy::new_ret_no_self)]
    pub fn new(message: impl Into<String>) -> SparkWaylandError {
        SparkWaylandError::flush(message)
    }

    /// The error for an error number of the C library.
    pub fn from_errno(errno: i32) -> SparkWaylandError {
        SparkWaylandError::flush_errno(errno)
    }
}

/// The events could not be read from the socket.
#[deprecated(
    since = "0.5.1",
    note = "use `SparkWaylandError::read` and `SparkWaylandError::read_errno`"
)]
pub struct SparkWaylandReadException;

#[allow(deprecated)]
impl SparkWaylandReadException {
    #[allow(clippy::new_ret_no_self)]
    pub fn new(message: impl Into<String>) -> SparkWaylandError {
        SparkWaylandError::read(message)
    }

    /// The error for an error number of the C library.
    pub fn from_errno(errno: i32) -> SparkWaylandError {
        SparkWaylandError::read_errno(errno)
    }
}

/// The compositor reported a protocol error.
#[deprecated(
    since = "0.5.1",
    note = "use `SparkWaylandError::protocol_error` and `SparkWaylandError::protocol_error_with_code`"
)]
pub struct SparkWaylandProtocolErrorException;

#[allow(deprecated)]
impl SparkWaylandProtocolErrorException {
    #[allow(clippy::new_ret_no_self)]
    pub fn new() -> SparkWaylandError {
        SparkWaylandError::protocol_error()
    }

    /// The error with the code and the message of the compositor.
    pub fn with_code(error_code: u32, error_message: impl Into<String>) -> SparkWaylandError {
        SparkWaylandError::protocol_error_with_code(error_code, error_message)
    }
}

#[cfg(test)]
mod tests {
    // Not from the reference, which has no tests for this file.
    use super::*;

    #[test]
    fn the_classes_keep_their_messages_and_their_place_in_the_hierarchy() {
        assert_eq!(SparkWaylandError::poll().message(), "poll failed");
        assert!(!SparkWaylandError::poll().is_network());
        assert_eq!(
            SparkWaylandError::flush_errno(32).message(),
            "wl_display_flush failed, errno: 32"
        );
        assert!(SparkWaylandError::flush_errno(32).is_network());
        assert_eq!(
            SparkWaylandError::read_errno(104).message(),
            "wl_display_read_events failed, errno: 104"
        );
        assert!(SparkWaylandError::read_errno(104).is_network());
        assert!(SparkWaylandError::network("x").is_network());
        assert_eq!(
            SparkWaylandError::protocol_error().message(),
            "protocol error"
        );
        let error = SparkWaylandError::protocol_error_with_code(3, "bad surface");
        assert_eq!(error.message(), "protocol error: 3 bad surface");
        assert_eq!(
            error.kind(),
            &SparkWaylandErrorKind::ProtocolError {
                error_code: 3,
                error_message: Some("bad surface".to_string())
            }
        );
    }

    /// Not from the reference: the deprecated factories give the errors of the constructors.
    #[test]
    #[allow(deprecated)]
    fn the_deprecated_factories_give_the_errors_of_the_constructors() {
        assert_eq!(SparkWaylandPollException::new(), SparkWaylandError::poll());
        assert_eq!(
            SparkWaylandNetworkException::new("x"),
            SparkWaylandError::network("x")
        );
        assert_eq!(
            SparkWaylandFlushException::new("x"),
            SparkWaylandError::flush("x")
        );
        assert_eq!(
            SparkWaylandFlushException::from_errno(32),
            SparkWaylandError::flush_errno(32)
        );
        assert_eq!(
            SparkWaylandReadException::new("x"),
            SparkWaylandError::read("x")
        );
        assert_eq!(
            SparkWaylandReadException::from_errno(104),
            SparkWaylandError::read_errno(104)
        );
        assert_eq!(
            SparkWaylandProtocolErrorException::new(),
            SparkWaylandError::protocol_error()
        );
        assert_eq!(
            SparkWaylandProtocolErrorException::with_code(3, "bad surface"),
            SparkWaylandError::protocol_error_with_code(3, "bad surface")
        );
    }

    #[test]
    fn an_error_shows_what_caused_it() {
        let error =
            SparkWaylandError::with_inner("Unable to connect to Wayland display", "no socket");
        assert_eq!(
            error.to_string(),
            "Unable to connect to Wayland display ---> no socket"
        );
        assert_eq!(error.inner(), Some("no socket"));
    }
}
