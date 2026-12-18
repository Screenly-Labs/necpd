# necpd

Synchronous Rust control and diagnostics for Sharp/NEC displays using the NEC external control protocol. Read power and health, query or set opcodes, and use typed commands for the display clock, schedules, proof of play, or picture profiles. The NEC Python SDK served as a protocol reference.

## Using the library

`Monitor<T>` takes any transport that implements `Transport` and its `protocol::ReadExact` supertrait. The built-in transports handle TCP and POSIX serial devices. Use `Monitor::open_for_monitor` to select a built-in transport at runtime, or pass a concrete transport to `Monitor::new`. Calls return `necpd::Result` with a typed `necpd::Error`. Model-specific capabilities vary, so check the result of each command.

```rust,no_run
# #[cfg(feature = "tcp")]
# fn main() -> necpd::Result<()> {
use necpd::{Monitor, PowerState};
use std::time::Duration;

let mut display = Monitor::open_for_monitor(
    "tcp://192.0.2.10",
    Duration::from_secs(2),
    "1",
)?;
if display.power_status_read()? == PowerState::On {
    let report = necpd::diagnostics::snapshot(&mut display)?;
    println!("{}", report.to_json());
}
# Ok(())
# }
# #[cfg(not(feature = "tcp"))]
# fn main() {}
```

The protocol and data types also work with default features disabled.

```rust
use necpd::{PowerState, protocol::parse_monitor_id};

assert_eq!(parse_monitor_id("1").unwrap(), b'A');
assert_eq!(PowerState::from_value(2), PowerState::Standby);
```

## Cargo features

| Feature | Default | Provides |
| --- | --- | --- |
| `serial` | On | 9600 baud, 8N1 POSIX serial transport on Unix |
| `tcp` | On | TCP transport, with port 7142 by default |
| `rpi` | Off | Internal display UART detection from the device tree on Linux Raspberry Pi Compute Modules. Enables `serial`. |
| `cli` | Off | The `necpd` command-line tool. Uses the enabled transports and adds the `detect` command on Linux with `rpi`. |

## Using the CLI from a checkout

```sh
cargo run --features cli -- --target tcp://192.0.2.10 status
cargo run --features cli,rpi -- detect
```

## Releases

Each `vYYYY.M.PATCH` tag publishes:

- **A GitHub Release** with the `necpd` CLI prebuilt for Linux (static musl: `x86_64`, `aarch64`, `armv7`), macOS (Apple Silicon and Intel) and Windows `x86_64`. It also has `SHA256SUMS`, a cosign `.sigstore.json` bundle for each file, and build-provenance attestations (`gh attestation verify <file> --repo Screenly-Labs/necpd`). The Linux builds include `detect`. The Windows build has the TCP transport only.
- **A container image** of the Linux CLI, `ghcr.io/screenly-labs/necpd`, for amd64, arm64 and arm/v7, tagged with the version, `YYYY.M` and `latest`:

  ```sh
  docker run --rm ghcr.io/screenly-labs/necpd --target tcp://192.0.2.10 status
  docker run --rm --device /dev/ttyS0 ghcr.io/screenly-labs/necpd --target /dev/ttyS0 status
  ```

The crate isn't on crates.io. To use the library, depend on a release tag:

```toml
necpd = { git = "https://github.com/Screenly-Labs/necpd", tag = "v2026.12.0" }
```

## Versioning

necpd uses calendar versioning like Anthias: `YYYY.M.PATCH`, with no leading zero on the month (for example `2026.12.0`), tagged `vYYYY.M.PATCH`. `PATCH` counts releases within the month, starting from 0. Cargo treats the year as the major version, so `necpd = "2026.12"` accepts any later release in the same year. Use `necpd = "~2026.12"` to stay within one month.

## License

MIT; see `LICENSE`.

## Acknowledgements

`necpd` is a Rust port of NEC Display Solutions' Python SDK, [necpdsdk](https://github.com/NECDisplaySolutions/necpdsdk), which is MIT-licensed. The SDK was used as the protocol reference, and its opcode reference (`data/controls.txt`) is bundled unchanged with NEC's license in `data/LICENSE-necpdsdk.txt`.
