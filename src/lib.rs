#![doc = include_str!("../README.md")]
// Every fallible function returns `protocol::Error`, documented once
// there; repeating it on ~150 commands would add nothing.
#![allow(clippy::missing_errors_doc)]

pub mod cancel;
pub mod client;
pub mod commands;
#[cfg(all(feature = "rpi", target_os = "linux"))]
pub mod detect;
pub mod diagnostics;
pub mod opcode_names;
pub mod opcodes;
pub mod protocol;
pub mod transport;

#[cfg(test)]
pub(crate) mod testing;

pub use cancel::CancelToken;
pub use client::{Monitor, OpcodeValue, PowerState, TimingReport};
pub use protocol::{Error, Result};
#[cfg(all(unix, feature = "serial"))]
pub use transport::SerialTransport;
#[cfg(feature = "tcp")]
pub use transport::TcpTransport;
pub use transport::{Target, Transport};
