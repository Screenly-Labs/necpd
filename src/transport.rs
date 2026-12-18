//! Synchronous transports for the NEC external control protocol.

use std::path::PathBuf;
use std::time::Duration;
#[cfg(any(all(unix, feature = "serial"), feature = "tcp"))]
use std::time::Instant;

use crate::protocol::{Error, ReadExact, Result};

#[cfg(all(unix, feature = "serial"))]
mod serial;
#[cfg(feature = "tcp")]
mod tcp;

#[cfg(all(unix, feature = "serial"))]
pub use serial::SerialTransport;
#[cfg(feature = "tcp")]
pub use tcp::TcpTransport;

/// Baud rate of the display's control port (`from_com_port`: 9600 8N1,
/// no flow control).
pub const BAUD_RATE: u32 = 9600;
/// TCP port of the LAN control interface.
pub const LAN_PORT: u16 = 7142;
/// The SDK's reply timeout (`constants.reply_timeout`).
pub const DEFAULT_REPLY_TIMEOUT: Duration = Duration::from_secs(7);
/// The SDK's TCP connect timeout (`constants.connect_timeout`).
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(2);

/// A connection to a display.
pub trait Transport: ReadExact + Send {
    /// Discard anything unread, then write `data` in full. The SDK
    /// flushes the input before every serial command so a late reply to
    /// an earlier one cannot be read as the answer to this one.
    fn send(&mut self, data: &[u8]) -> Result<()>;
    /// Close and open the connection again, to resynchronise after a
    /// protocol error (`NECPD.reopen`).
    fn reopen(&mut self) -> Result<()>;
    /// The reply timeout.
    fn timeout(&self) -> Duration;
    /// Change the reply timeout (e.g. to wait for an unsolicited reply).
    fn set_timeout(&mut self, timeout: Duration);
}

impl<T: Transport + ?Sized> ReadExact for Box<T> {
    fn read_exact_timeout(&mut self, buf: &mut [u8]) -> Result<()> {
        (**self).read_exact_timeout(buf)
    }
}

impl<T: Transport + ?Sized> Transport for Box<T> {
    fn send(&mut self, data: &[u8]) -> Result<()> {
        (**self).send(data)
    }
    fn reopen(&mut self) -> Result<()> {
        (**self).reopen()
    }
    fn timeout(&self) -> Duration {
        (**self).timeout()
    }
    fn set_timeout(&mut self, timeout: Duration) {
        (**self).set_timeout(timeout);
    }
}

#[cfg(any(all(unix, feature = "serial"), feature = "tcp"))]
fn remaining(deadline: Instant) -> Result<Duration> {
    deadline
        .checked_duration_since(Instant::now())
        .filter(|d| !d.is_zero())
        .ok_or(Error::Timeout)
}

/// Where a display is reached.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    /// Path to a serial device.
    Serial(PathBuf),
    /// LAN host or socket address.
    Lan(String),
}

impl Target {
    /// `/dev/...` (or any path) is a serial port; `tcp://host[:port]` or
    /// `host[:port]` is the LAN port. This mirrors `NECPD.open`, which
    /// treats anything that parses as an IP address as LAN.
    #[must_use]
    pub fn parse(value: &str) -> Self {
        let value = value.trim();
        if let Some(rest) = value.strip_prefix("tcp://") {
            return Target::Lan(rest.trim_end_matches('/').to_string());
        }
        if value.starts_with('/') {
            Target::Serial(PathBuf::from(value))
        } else {
            Target::Lan(value.to_string())
        }
    }

    /// Open a transport to this target.
    pub fn open(&self, timeout: Duration) -> Result<Box<dyn Transport>> {
        #[cfg(not(any(all(unix, feature = "serial"), feature = "tcp")))]
        let _ = timeout;
        match self {
            #[cfg(all(unix, feature = "serial"))]
            Self::Serial(path) => Ok(Box::new(SerialTransport::open(path, timeout)?)),
            #[cfg(not(all(unix, feature = "serial")))]
            Self::Serial(_) => Err(Error::TransportUnavailable("serial")),
            #[cfg(feature = "tcp")]
            Self::Lan(address) => Ok(Box::new(TcpTransport::connect(address, timeout)?)),
            #[cfg(not(feature = "tcp"))]
            Self::Lan(_) => Err(Error::TransportUnavailable("tcp")),
        }
    }
}

impl std::fmt::Display for Target {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Target::Serial(path) => write!(f, "{}", path.display()),
            Target::Lan(address) => write!(f, "tcp://{address}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_targets() {
        assert_eq!(
            Target::parse("/dev/ttyS0"),
            Target::Serial(PathBuf::from("/dev/ttyS0"))
        );
        assert_eq!(
            Target::parse("tcp://192.168.1.10"),
            Target::Lan("192.168.1.10".into())
        );
        assert_eq!(
            Target::parse("192.168.1.10:7142"),
            Target::Lan("192.168.1.10:7142".into())
        );
    }
}
