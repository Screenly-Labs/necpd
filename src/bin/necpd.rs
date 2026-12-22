//! `necpd`: talk to a Sharp/NEC display from a shell.
//!
//! For checking a display by hand:
//!
//! ```text
//! necpd detect
//! necpd status
//! necpd diagnostics
//! necpd --target tcp://192.0.2.10 power off
//! necpd get 0x0060
//! ```

use std::process::ExitCode;
use std::time::Duration;

#[cfg(all(feature = "rpi", target_os = "linux"))]
use necpd::detect;
use necpd::diagnostics;
use necpd::{Monitor, PowerState, Transport, opcode_names, opcodes};

const USAGE: &str = "\
usage: necpd [--target PATH|tcp://HOST[:PORT]] [--monitor-id ID] [--timeout MS] COMMAND
       necpd --version

On Linux with the rpi feature, --target defaults to the detected Compute Module UART.

commands:
  detect                 show the Compute Module and the UART wired to the display
  status                 power state
  power on|off|standby   set the power state (standby is off: the display
                         sleeps like on the remote's power key)
  info                   model, serial number, firmware
  diagnostics            everything the display reports, as JSON
  get OPCODE             read a parameter (hex 0x0060 or decimal)
  set OPCODE VALUE       write a parameter
  ir KEY...              press remote control keys (power, menu, hdmi1, ...)
  watchdog-reset         reset the Compute Module watchdog timer
  capabilities           the display's capability string
  clock                  the display's real-time clock
  opcodes                list known opcodes and their names";

struct Args {
    target: Option<String>,
    monitor_id: String,
    timeout: Duration,
    command: Vec<String>,
}

fn parse_args() -> Result<Args, String> {
    let mut args = Args {
        target: None,
        monitor_id: "1".into(),
        timeout: Duration::from_secs(2),
        command: Vec::new(),
    };
    let mut it = std::env::args().skip(1);
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--target" => args.target = Some(it.next().ok_or("--target needs a value")?),
            "--monitor-id" => args.monitor_id = it.next().ok_or("--monitor-id needs a value")?,
            "--timeout" => {
                let ms: u64 = it
                    .next()
                    .ok_or("--timeout needs a value")?
                    .parse()
                    .map_err(|_| "--timeout must be milliseconds")?;
                args.timeout = Duration::from_millis(ms);
            }
            "-h" | "--help" => return Err(String::new()),
            "-V" | "--version" => {
                println!("necpd {}", env!("CARGO_PKG_VERSION"));
                std::process::exit(0);
            }
            _ => {
                args.command.push(arg);
                args.command.extend(it.by_ref());
            }
        }
    }
    if args.command.is_empty() {
        return Err(String::new());
    }
    Ok(args)
}

fn number(s: &str) -> Result<u16, String> {
    let parsed = match s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        Some(hex) => u16::from_str_radix(hex, 16),
        None => s.parse(),
    };
    parsed.map_err(|_| format!("not a 16-bit number: {s}"))
}

#[cfg(all(feature = "rpi", target_os = "linux"))]
fn print_detection() {
    let d = detect::detect();
    println!(
        "model:          {}",
        d.model.as_deref().unwrap_or("unknown")
    );
    println!(
        "compute module: {}",
        d.compute_module
            .map_or_else(|| "no".into(), necpd::detect::ComputeModule::name)
    );
    println!(
        "display UART:   {}",
        d.serial_port.as_ref().map_or_else(
            || "not found".into(),
            |p| format!("{} ({})", p.display(), d.method.unwrap_or("?"))
        )
    );
    for warning in &d.warnings {
        log::warn!("{warning}");
    }
}

fn inferred_target() -> Result<String, String> {
    #[cfg(all(feature = "rpi", target_os = "linux"))]
    if let Some(port) = detect::detect().serial_port {
        return Ok(port.display().to_string());
    }
    Err("no display UART found; pass --target".into())
}

fn open(args: &Args) -> Result<Monitor<Box<dyn Transport>>, String> {
    let target = match &args.target {
        Some(t) => t.clone(),
        None => inferred_target()?,
    };
    Monitor::open_for_monitor(&target, args.timeout, &args.monitor_id)
        .map_err(|e| format!("{target}: {e}"))
}

fn run(args: &Args) -> Result<(), String> {
    let cmd: Vec<&str> = args.command.iter().map(String::as_str).collect();
    match cmd.as_slice() {
        ["detect"] => {
            #[cfg(all(feature = "rpi", target_os = "linux"))]
            {
                print_detection();
                return Ok(());
            }
            #[cfg(not(all(feature = "rpi", target_os = "linux")))]
            return Err("Compute Module detection requires Linux and the rpi feature".into());
        }
        ["opcodes"] => {
            for op in opcode_names::get_opcode_list() {
                println!(
                    "{op:#06x}  {}",
                    opcode_names::opcode_to_nice_name(op).unwrap_or("")
                );
            }
            return Ok(());
        }
        _ => {}
    }
    let mut m = open(args)?;
    let e = |e: necpd::Error| e.to_string();
    match cmd.as_slice() {
        ["status"] => println!("{}", m.power_status_read().map_err(e)?.name()),
        ["power", state] => {
            let state = match *state {
                "on" => PowerState::On,
                // The display has one sleep state, set as off (0004);
                // 0002 is echoed and ignored.
                "off" | "standby" => PowerState::Off,
                other => return Err(format!("unknown power state {other}")),
            };
            println!("{}", m.power_status_set(state).map_err(e)?.name());
        }
        ["info"] => {
            println!("model:    {}", m.model_name_read().map_err(e)?);
            println!("serial:   {}", m.serial_number_read().map_err(e)?);
            for (i, fw) in m.firmware_versions_list().map_err(e)?.iter().enumerate() {
                println!("firmware {i}: {fw}");
            }
        }
        ["diagnostics"] => println!("{}", diagnostics::snapshot(&mut m).map_err(e)?.to_json()),
        ["get", opcode] => {
            let opcode = number(opcode)?;
            let v = m.get_parameter(opcode).map_err(e)?;
            let name = opcode_names::opcode_to_nice_name(opcode).unwrap_or("?");
            let text = opcode_names::opcode_value_to_nice_value_name(opcode, v.current_value)
                .map(|t| format!(" ({t})"))
                .unwrap_or_default();
            println!(
                "{opcode:#06x} {name}: {}{text} (max {}, {})",
                v.current_value,
                v.max_value,
                if v.supported() {
                    "supported"
                } else {
                    "not supported"
                }
            );
        }
        ["set", opcode, value] => {
            let v = m
                .set_parameter(number(opcode)?, number(value)?)
                .map_err(e)?;
            println!("{} (result {})", v.current_value, v.result);
        }
        ["ir", keys @ ..] if !keys.is_empty() => {
            m.send_ir_remote_control_codes(keys).map_err(e)?;
        }
        ["watchdog-reset"] => {
            m.set_parameter(opcodes::COMPUTE_MODULE_WATCHDOG_TIMER_RESET, 1)
                .map_err(e)?;
        }
        ["capabilities"] => println!("{}", m.capabilities().map_err(e)?),
        ["clock"] => {
            let d = m.date_and_time_read().map_err(e)?;
            println!(
                "20{:02}-{:02}-{:02} {:02}:{:02} (daylight savings {})",
                d.year, d.month, d.day, d.hour, d.minute, d.daylight_savings
            );
        }
        _ => return Err(String::new()),
    }
    Ok(())
}

fn main() -> ExitCode {
    env_logger::Builder::new()
        .filter_level(log::LevelFilter::Warn)
        .format(|buf, record| std::io::Write::write_fmt(buf, format_args!("{}\n", record.args())))
        .init();
    let result = parse_args().and_then(|args| run(&args));
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) if msg.is_empty() => {
            log::error!("{USAGE}");
            ExitCode::from(2)
        }
        Err(msg) => {
            log::error!("necpd: {msg}");
            ExitCode::FAILURE
        }
    }
}
