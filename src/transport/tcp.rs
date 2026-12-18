use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::time::{Duration, Instant};

use super::{CONNECT_TIMEOUT, LAN_PORT, Transport, remaining};
use crate::protocol::{Error, ReadExact, Result};

/// The display's LAN control port.
pub struct TcpTransport {
    address: SocketAddr,
    stream: TcpStream,
    timeout: Duration,
}

impl TcpTransport {
    /// Connect to `address` (`host:port`; the port defaults to 7142).
    pub fn connect(address: &str, timeout: Duration) -> Result<Self> {
        let address = resolve(address)?;
        let stream = connect(address, timeout)?;
        Ok(Self {
            address,
            stream,
            timeout,
        })
    }

    #[must_use]
    /// The resolved socket address of the monitor.
    pub fn address(&self) -> SocketAddr {
        self.address
    }
}

fn resolve(address: &str) -> Result<SocketAddr> {
    let with_port = if address.parse::<SocketAddr>().is_ok() || has_port(address) {
        address.to_string()
    } else {
        format!("{address}:{LAN_PORT}")
    };
    with_port
        .to_socket_addrs()?
        .next()
        .ok_or_else(|| Error::InvalidArgument(format!("cannot resolve {address:?}")))
}

fn has_port(address: &str) -> bool {
    // host:port, but not a bare IPv6 address.
    match address.rsplit_once(':') {
        Some((host, port)) => !host.contains(':') && port.parse::<u16>().is_ok(),
        None => false,
    }
}

fn connect(address: SocketAddr, timeout: Duration) -> Result<TcpStream> {
    let stream = TcpStream::connect_timeout(&address, CONNECT_TIMEOUT.min(timeout))?;
    stream.set_read_timeout(Some(timeout))?;
    stream.set_nodelay(true)?;
    Ok(stream)
}

impl ReadExact for TcpTransport {
    fn read_exact_timeout(&mut self, buf: &mut [u8]) -> Result<()> {
        let deadline = Instant::now() + self.timeout;
        let mut filled = 0;
        while filled < buf.len() {
            self.stream.set_read_timeout(Some(remaining(deadline)?))?;
            match self.stream.read(&mut buf[filled..]) {
                Ok(0) => return Err(Error::Io(io::ErrorKind::UnexpectedEof.into())),
                Ok(n) => filled += n,
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(e) => return Err(e.into()),
            }
        }
        Ok(())
    }
}

impl Transport for TcpTransport {
    fn send(&mut self, data: &[u8]) -> Result<()> {
        let deadline = Instant::now() + self.timeout;
        let mut unsent = data;
        while !unsent.is_empty() {
            self.stream.set_write_timeout(Some(remaining(deadline)?))?;
            match self.stream.write(unsent) {
                Ok(0) => return Err(io::Error::from(io::ErrorKind::WriteZero).into()),
                Ok(n) => unsent = &unsent[n..],
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(e) => return Err(e.into()),
            }
        }
        Ok(())
    }

    fn reopen(&mut self) -> Result<()> {
        self.stream = connect(self.address, self.timeout)?;
        Ok(())
    }

    fn timeout(&self) -> Duration {
        self.timeout
    }

    fn set_timeout(&mut self, timeout: Duration) {
        self.timeout = timeout;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_the_default_port() {
        assert_eq!(resolve("127.0.0.1").unwrap().port(), LAN_PORT);
        assert_eq!(resolve("127.0.0.1:9").unwrap().port(), 9);
        assert!(!has_port("::1"));
    }
}
