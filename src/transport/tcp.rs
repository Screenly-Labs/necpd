use std::io::{self, Read, Write};
use std::net::{IpAddr, SocketAddr, TcpStream, ToSocketAddrs};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread;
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
        let limit = CONNECT_TIMEOUT.min(timeout);
        let address = resolve(address, limit)?;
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

/// Resolve `address`, adding the default port. A literal IP address is
/// used as is; a host name is looked up on a worker thread, bounded by
/// `limit`, because the system resolver has no timeout of its own.
fn resolve(address: &str, limit: Duration) -> Result<SocketAddr> {
    resolve_with(address, limit, |host| {
        host.to_socket_addrs().map(Iterator::collect)
    })
}

fn resolve_with(
    address: &str,
    limit: Duration,
    lookup: impl FnOnce(String) -> io::Result<Vec<SocketAddr>> + Send + 'static,
) -> Result<SocketAddr> {
    if let Ok(literal) = address.parse::<SocketAddr>() {
        return Ok(literal);
    }
    if let Ok(ip) = address.parse::<IpAddr>() {
        return Ok(SocketAddr::new(ip, LAN_PORT));
    }
    let with_port = if has_port(address) {
        address.to_string()
    } else {
        format!("{address}:{LAN_PORT}")
    };
    if let Ok(literal) = with_port.parse::<SocketAddr>() {
        return Ok(literal);
    }
    let (tx, rx) = mpsc::channel();
    // A stalled lookup is abandoned rather than waited for; the thread
    // exits on its own once the resolver gives up.
    thread::Builder::new()
        .name("necpd-resolve".into())
        .spawn(move || {
            let _ = tx.send(lookup(with_port));
        })?;
    let addresses = match rx.recv_timeout(limit) {
        Ok(result) => result?,
        Err(RecvTimeoutError::Timeout) => return Err(Error::Timeout),
        Err(RecvTimeoutError::Disconnected) => Vec::new(),
    };
    addresses
        .into_iter()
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
        let limit = Duration::from_secs(1);
        assert_eq!(resolve("127.0.0.1", limit).unwrap().port(), LAN_PORT);
        assert_eq!(resolve("127.0.0.1:9", limit).unwrap().port(), 9);
        assert_eq!(resolve("::1", limit).unwrap().port(), LAN_PORT);
        assert!(!has_port("::1"));
    }

    #[test]
    fn literal_addresses_skip_the_resolver() {
        let address = resolve_with("192.0.2.10", Duration::ZERO, |_| {
            unreachable!("a literal address needs no lookup")
        })
        .unwrap();
        assert_eq!(address, "192.0.2.10:7142".parse().unwrap());
    }

    #[test]
    fn host_names_get_the_default_port() {
        let address = resolve_with("display.example", Duration::from_secs(1), |host| {
            assert_eq!(host, "display.example:7142");
            Ok(vec!["192.0.2.10:7142".parse().unwrap()])
        })
        .unwrap();
        assert_eq!(address.port(), LAN_PORT);
    }

    #[test]
    fn a_stalled_lookup_times_out() {
        let (release, wait) = mpsc::channel::<()>();
        let started = Instant::now();
        let error = resolve_with("display.example", Duration::from_millis(50), move |_| {
            let _ = wait.recv();
            Ok(Vec::new())
        })
        .unwrap_err();
        assert!(matches!(error, Error::Timeout), "{error:?}");
        assert!(started.elapsed() < Duration::from_secs(1));
        let _ = release.send(());
    }

    #[test]
    fn an_empty_lookup_is_an_invalid_argument() {
        let error = resolve_with(
            "display.example",
            Duration::from_secs(1),
            |_| Ok(Vec::new()),
        )
        .unwrap_err();
        assert!(matches!(error, Error::InvalidArgument(_)), "{error:?}");
    }
}
