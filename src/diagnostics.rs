//! One health snapshot of a display: everything it reports about itself.
//!
//! Each field is read on its own, and a field the display does not
//! support (older firmware, a model without fans...) is recorded as an
//! error instead of failing the snapshot. The one exception is the
//! first read, the power state: if that gets no answer the display is
//! not there, and asking 30 more questions would only multiply the
//! timeout.

use std::fmt::Write as _;

use crate::client::Monitor;
use crate::opcode_names;
use crate::opcodes;
use crate::protocol::{Error, Result};
use crate::transport::Transport;

/// A loosely typed value, so the snapshot converts to JSON or a Python
/// dict without a serialisation framework.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// The field has no value.
    Null,
    /// Boolean field.
    Bool(bool),
    /// Integer reading or code.
    Int(i64),
    /// Floating-point reading.
    Float(f64),
    /// Text field.
    Text(String),
    /// Ordered list of values.
    List(Vec<Value>),
    /// Named fields in snapshot order.
    Map(Vec<(String, Value)>),
}

impl Value {
    fn map(entries: impl IntoIterator<Item = (&'static str, Value)>) -> Self {
        Value::Map(
            entries
                .into_iter()
                .map(|(k, v)| (k.to_string(), v))
                .collect(),
        )
    }

    fn error(err: &Error) -> Self {
        Value::map([("error", Value::Text(err.to_string()))])
    }

    /// Compact JSON.
    #[must_use]
    pub fn to_json(&self) -> String {
        let mut out = String::new();
        self.write_json(&mut out);
        out
    }

    fn write_json(&self, out: &mut String) {
        match self {
            Value::Null => out.push_str("null"),
            Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
            Value::Int(i) => {
                let _ = write!(out, "{i}");
            }
            // JSON has no NaN or infinity.
            Value::Float(f) => {
                if f.is_finite() {
                    let _ = write!(out, "{f}");
                } else {
                    out.push_str("null");
                }
            }
            Value::Text(s) => write_json_string(out, s),
            Value::List(items) => {
                out.push('[');
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    item.write_json(out);
                }
                out.push(']');
            }
            Value::Map(entries) => {
                out.push('{');
                for (i, (k, v)) in entries.iter().enumerate() {
                    if i > 0 {
                        out.push(',');
                    }
                    write_json_string(out, k);
                    out.push(':');
                    v.write_json(out);
                }
                out.push('}');
            }
        }
    }
}

fn write_json_string(out: &mut String, s: &str) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if u32::from(c) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", u32::from(c));
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

fn text(s: impl Into<String>) -> Value {
    Value::Text(s.into())
}

/// Compute Module slot settings worth reporting (opcode, key). Their
/// values are decoded with NEC's names where `controls.txt` has them.
const COMPUTE_MODULE_SETTINGS: &[(u16, &str)] = &[
    (opcodes::COMPUTE_MODULE_POWER_SUPPLY, "power_supply"),
    (opcodes::COMPUTE_MODULE_AUTO_POWER_ON, "auto_power_on"),
    (opcodes::COMPUTE_MODULE_AUTO_SHUTDOWN, "auto_shutdown"),
    (
        opcodes::COMPUTE_MODULE_POWER_SUPPLY_OFF_DELAY,
        "power_supply_off_delay",
    ),
    (opcodes::COMPUTE_MODULE_MONITOR_CONTROL, "monitor_control"),
    (opcodes::COMPUTE_MODULE_SHUTDOWN_SIGNAL, "shutdown_signal"),
    (opcodes::COMPUTE_MODULE_IR_SIGNAL, "ir_signal"),
    (
        opcodes::COMPUTE_MODULE_WATCHDOG_TIMER_ENABLE,
        "watchdog_enable",
    ),
    (
        opcodes::COMPUTE_MODULE_WATCHDOG_TIMER_START_UP_TIME,
        "watchdog_start_up_time",
    ),
    (
        opcodes::COMPUTE_MODULE_WATCHDOG_TIMER_PERIOD_TIME,
        "watchdog_period_time",
    ),
    (opcodes::COMPUTE_MODULE_FAN_POWER_MODE, "fan_power_mode"),
    (opcodes::COMPUTE_MODULE_FAN_POWER_STATUS, "fan_power_status"),
];

/// Picture/audio state worth reporting.
const STATE_SETTINGS: &[(u16, &str)] = &[
    (opcodes::INPUT, "input"),
    (opcodes::PICTURE__BRIGHTNESS, "brightness"),
    (opcodes::ROOM_LIGHT_SENSING, "room_light_sensing"),
    (opcodes::AUDIO__AUDIO_VOLUME, "volume"),
    (opcodes::AUDIO__MUTE, "mute"),
    (opcodes::SCREEN_MUTE, "screen_mute"),
    (opcodes::POWER_SAVE, "power_save"),
];

fn decode_setting(opcode: u16, result: Result<crate::OpcodeValue>) -> Result<Value> {
    let v = result?;
    if !v.supported() {
        return Err(Error::NotSupported);
    }
    let mut entries = vec![
        ("value", Value::Int(i64::from(v.current_value))),
        ("max", Value::Int(i64::from(v.max_value))),
    ];
    if let Some(name) = opcode_names::opcode_value_to_nice_value_name(opcode, v.current_value) {
        entries.push(("text", text(name)));
    }
    Ok(Value::map(entries))
}

/// Brightness while the ambient light sensor sets it.
///
/// With Room Light Sensing on, a display such as the V404 dims the
/// backlight itself and refuses `PICTURE__BRIGHTNESS` with an
/// "unsupported" result, though the same display reads it (e.g. 70 of
/// 100) once the sensing is off. Reporting that as "not supported by
/// this display" is wrong, so the error is replaced by what is going
/// on. Any other brightness error, or one with the sensing off, stays.
fn explain_automatic_brightness(settings: &mut [(String, Value)]) {
    let not_supported = Value::error(&Error::NotSupported);
    let sensing = settings.iter().find_map(|(k, v)| match v {
        Value::Map(fields) if k == "room_light_sensing" => {
            let value = fields.iter().find_map(|(f, v)| match v {
                Value::Int(n) if f == "value" => Some(*n),
                _ => None,
            })?;
            let mode = fields.iter().find_map(|(f, v)| match v {
                Value::Text(t) if f == "text" => Some(t.clone()),
                _ => None,
            });
            Some((value, mode))
        }
        _ => None,
    });
    // 1 is Off; Mode 1 and Mode 2 hand the backlight to the sensor.
    let Some((value, mode)) = sensing.filter(|(value, _)| *value >= 2) else {
        return;
    };
    for (key, field) in settings.iter_mut() {
        if key == "brightness" && *field == not_supported {
            let mode = mode
                .clone()
                .unwrap_or_else(|| format!("mode {}", value - 1));
            *field = Value::map([
                ("automatic", Value::Bool(true)),
                ("controlled_by", text("room_light_sensing")),
                ("text", text(format!("Set by Room Light Sensing ({mode})"))),
            ]);
        }
    }
}

/// Compute Module fields on the display's Service Menu, which its
/// Setting Lock (default on, passcode 0000) hides from external control.
const SERVICE_MENU: &[&str] = &[
    "monitor_control",
    "shutdown_signal",
    "ir_signal",
    "watchdog_enable",
];

/// Service Menu timers, each used only while its switch is enabled.
const SERVICE_MENU_TIMERS: &[(&str, &str, &str)] = &[
    (
        "power_supply_off_delay",
        "shutdown_signal",
        "Shutdown Signal",
    ),
    (
        "watchdog_start_up_time",
        "watchdog_enable",
        "the watchdog timer",
    ),
    (
        "watchdog_period_time",
        "watchdog_enable",
        "the watchdog timer",
    ),
];

fn int_field(fields: &[(String, Value)], key: &str, field: &str) -> Option<i64> {
    fields.iter().find_map(|(k, v)| match v {
        Value::Map(inner) if k == key => inner.iter().find_map(|(f, v)| match v {
            Value::Int(n) if f == field => Some(*n),
            _ => None,
        }),
        _ => None,
    })
}

/// Why Compute Module fields read as unsupported, where it is known.
///
/// A display in the P/V xx4 series (CM3 slot) keeps Monitor Control,
/// Shutdown Signal, IR Signal and the watchdog timer on its Compute
/// Module Service Menu. While the menu's Setting Lock is on, its
/// default, those opcodes answer "unsupported" even though the settings
/// are in force: Monitor Control reads unsupported over the very link
/// it enables. The lock also comes back on by itself (a V404 read all
/// four, then none after being put in standby). So when all four are
/// unsupported but the slot's power supply reads, they are reported as
/// locked. Otherwise, a timer that is unsupported while its switch is
/// disabled is reported as inactive. Anything else stays an error.
fn explain_compute_module(fields: &mut [(String, Value)]) {
    let not_supported = Value::error(&Error::NotSupported);
    let is_unsupported = |fields: &[(String, Value)], key: &str| {
        fields.iter().any(|(k, v)| k == key && *v == not_supported)
    };
    let locked = int_field(fields, "power_supply", "value").is_some()
        && SERVICE_MENU.iter().all(|key| is_unsupported(fields, key));
    for (key, field) in fields.iter_mut() {
        if *field != not_supported {
            continue;
        }
        let timer = SERVICE_MENU_TIMERS.iter().find(|(k, ..)| k == key);
        if locked && (SERVICE_MENU.contains(&key.as_str()) || timer.is_some()) {
            *field = Value::map([
                ("locked", Value::Bool(true)),
                (
                    "text",
                    text("Hidden while the Compute Module Service Menu's Setting Lock is on"),
                ),
            ]);
        }
    }
    if locked {
        return;
    }
    for (timer, switch, label) in SERVICE_MENU_TIMERS {
        // 1 is Disable for both switches.
        if int_field(fields, switch, "value") != Some(1) {
            continue;
        }
        for (key, field) in fields.iter_mut() {
            if key == timer && *field == not_supported {
                *field = Value::map([
                    ("inactive", Value::Bool(true)),
                    ("text", text(format!("Used only while {label} is enabled"))),
                ]);
            }
        }
    }
}

/// Reads fields one by one, and stops reading once the display stops
/// answering, so a display that goes away mid-snapshot costs one
/// timeout rather than one per field. A cancelled read stops it too,
/// and fails the whole snapshot (see [`snapshot`]).
struct Collector<'a, T: Transport> {
    monitor: &'a mut Monitor<T>,
    out: Vec<(String, Value)>,
    stopped: Option<String>,
    cancelled: bool,
}

impl<T: Transport> Collector<'_, T> {
    fn add<R>(
        &mut self,
        key: &str,
        read: impl FnOnce(&mut Monitor<T>) -> Result<R>,
        convert: impl FnOnce(R) -> Value,
    ) {
        if self.stopped.is_some() || self.cancelled {
            return;
        }
        let value = match read(self.monitor) {
            Ok(r) => convert(r),
            Err(Error::Cancelled) => {
                self.cancelled = true;
                return;
            }
            Err(e) => {
                if matches!(e, Error::Timeout | Error::Io(_)) {
                    log::warn!("snapshot stopped at {key}: {e}");
                    self.stopped = Some(format!("stopped at {key}: {e}"));
                } else {
                    log::debug!("snapshot field {key}: {e}");
                }
                Value::error(&e)
            }
        };
        self.out.push((key.to_string(), value));
    }

    fn settings(&mut self, key: &str, table: &[(u16, &str)]) {
        let mut inner = Collector {
            monitor: &mut *self.monitor,
            out: Vec::new(),
            stopped: self.stopped.take(),
            cancelled: self.cancelled,
        };
        for (opcode, name) in table {
            let opcode = *opcode;
            inner.add(
                name,
                |m| decode_setting(opcode, m.get_parameter(opcode)),
                |v| v,
            );
        }
        self.stopped = inner.stopped;
        self.cancelled = inner.cancelled;
        self.out.push((key.to_string(), Value::Map(inner.out)));
    }
}

/// Leave room in the viewer's 60-second reply budget for the wire lock and connection.
const SNAPSHOT_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(45);

/// Read the display health snapshot. If the display stops replying or
/// the budget expires after the power query, return an incomplete report.
///
/// With a [`CancelToken`](crate::CancelToken) attached to `m`, cancelling
/// it stops the snapshot before its next command and returns
/// [`Error::Cancelled`] rather than a partial report, so a caller can
/// keep its previous report and give the line to a more urgent command.
pub fn snapshot<T: Transport>(m: &mut Monitor<T>) -> Result<Value> {
    m.within(SNAPSHOT_TIMEOUT, collect_snapshot)
}

fn collect_snapshot<T: Transport>(m: &mut Monitor<T>) -> Result<Value> {
    let power = m.power_status_read()?;
    let mut c = Collector {
        monitor: m,
        out: vec![("power".to_string(), text(power.name()))],
        stopped: None,
        cancelled: false,
    };
    c.add("model", Monitor::model_name_read, text);
    c.add("serial_number", Monitor::serial_number_read, text);
    c.add("firmware", Monitor::firmware_versions_list, |v| {
        Value::List(v.into_iter().map(text).collect())
    });
    c.add(
        "self_diagnosis",
        Monitor::self_diagnosis_status_read,
        |codes| {
            Value::List(
                codes
                    .into_iter()
                    .map(|code| {
                        Value::map([
                            ("code", Value::Int(i64::from(code))),
                            ("text", text(crate::client::describe_diagnostic_code(code))),
                            ("ok", Value::Bool(code == 0)),
                        ])
                    })
                    .collect(),
            )
        },
    );
    c.add(
        "temperatures",
        Monitor::get_temperature_sensor_values,
        |v| {
            v.map_or(Value::Null, |readings| {
                Value::List(
                    readings
                        .into_iter()
                        .map(|t| {
                            Value::map([
                                ("sensor", Value::Int(i64::from(t.sensor))),
                                ("celsius", Value::Float(t.celsius)),
                            ])
                        })
                        .collect(),
                )
            })
        },
    );
    c.add("fans", Monitor::get_fan_statuses, |v| {
        v.map_or(Value::Null, |fans| {
            Value::List(
                fans.into_iter()
                    .map(|f| {
                        Value::map([
                            ("fan", Value::Int(i64::from(f.fan))),
                            ("status", text(f.text)),
                            ("ok", Value::Bool(!f.is_error())),
                        ])
                    })
                    .collect(),
            )
        })
    });
    c.add("power_on_hours", Monitor::get_power_on_hours, Value::Float);
    c.add(
        "total_operating_hours",
        Monitor::get_total_operating_hours,
        Value::Float,
    );
    c.add("timing", Monitor::timing_report_text, text);
    c.add("clock", Monitor::date_and_time_read, |d| {
        text(format!(
            "20{:02}-{:02}-{:02} {:02}:{:02}",
            d.year, d.month, d.day, d.hour, d.minute
        ))
    });
    c.add("lan_mac", Monitor::lan_mac_address_read, |a| text(a.mac));
    c.add("lan_ip", Monitor::ip_address_read, |a| text(a.ip));
    c.settings("settings", STATE_SETTINGS);
    if let Some((_, Value::Map(settings))) = c.out.last_mut() {
        explain_automatic_brightness(settings);
    }
    c.settings("compute_module", COMPUTE_MODULE_SETTINGS);
    if let Some((_, Value::Map(fields))) = c.out.last_mut() {
        explain_compute_module(fields);
    }
    if c.cancelled {
        return Err(Error::Cancelled);
    }
    if let Some(reason) = c.stopped {
        c.out.push(("incomplete".to_string(), text(reason)));
    }
    Ok(Value::Map(c.out))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{Fake, monitor};

    fn setting(value: i64, max: i64, label: Option<&str>) -> Value {
        let mut fields = vec![
            ("value".to_string(), Value::Int(value)),
            ("max".to_string(), Value::Int(max)),
        ];
        if let Some(label) = label {
            fields.push(("text".to_string(), text(label)));
        }
        Value::Map(fields)
    }

    fn state(brightness: Value, sensing: Value) -> Vec<(String, Value)> {
        vec![
            ("brightness".to_string(), brightness),
            ("room_light_sensing".to_string(), sensing),
        ]
    }

    #[test]
    fn brightness_set_by_room_light_sensing_is_not_unsupported() {
        // A V404 with Room Light Sensing on Mode 1: brightness comes
        // back "unsupported" though the display has it.
        let mut settings = state(
            Value::error(&Error::NotSupported),
            setting(2, 3, Some("Mode 1")),
        );
        explain_automatic_brightness(&mut settings);
        assert_eq!(
            settings[0].1.to_json(),
            r#"{"automatic":true,"controlled_by":"room_light_sensing","text":"Set by Room Light Sensing (Mode 1)"}"#
        );
    }

    #[test]
    fn brightness_unsupported_with_sensing_off_stays_unsupported() {
        let unsupported = Value::error(&Error::NotSupported);
        let mut settings = state(unsupported.clone(), setting(1, 3, Some("Off")));
        explain_automatic_brightness(&mut settings);
        assert_eq!(settings[0].1, unsupported);
    }

    #[test]
    fn brightness_unsupported_without_sensing_stays_unsupported() {
        let unsupported = Value::error(&Error::NotSupported);
        let mut settings = state(unsupported.clone(), Value::error(&Error::NotSupported));
        explain_automatic_brightness(&mut settings);
        assert_eq!(settings[0].1, unsupported);
    }

    #[test]
    fn other_brightness_errors_and_readings_are_kept() {
        let timeout = Value::error(&Error::Timeout);
        let mut settings = state(timeout.clone(), setting(2, 3, Some("Mode 1")));
        explain_automatic_brightness(&mut settings);
        assert_eq!(settings[0].1, timeout);

        let reading = setting(70, 100, None);
        let mut settings = state(reading.clone(), setting(3, 3, None));
        explain_automatic_brightness(&mut settings);
        assert_eq!(settings[0].1, reading);
    }

    #[test]
    fn unlabelled_sensing_mode_is_named_by_number() {
        let mut settings = state(Value::error(&Error::NotSupported), setting(3, 3, None));
        explain_automatic_brightness(&mut settings);
        assert!(
            settings[0]
                .1
                .to_json()
                .contains("Room Light Sensing (mode 2)")
        );
    }

    fn compute_module(unlocked: bool) -> Vec<(String, Value)> {
        let unsupported = || Value::error(&Error::NotSupported);
        let field = |key: &str, value: Value| (key.to_string(), value);
        let switch = |value: i64| {
            if unlocked {
                setting(
                    value,
                    2,
                    Some(if value == 2 { "Enable" } else { "Disable" }),
                )
            } else {
                unsupported()
            }
        };
        vec![
            field("power_supply", setting(2, 2, Some("On"))),
            field("auto_power_on", setting(2, 2, Some("Enable"))),
            field("auto_shutdown", unsupported()),
            field("power_supply_off_delay", unsupported()),
            field("monitor_control", switch(2)),
            field("shutdown_signal", switch(1)),
            field("ir_signal", switch(2)),
            field("watchdog_enable", switch(1)),
            field("watchdog_start_up_time", unsupported()),
            field("watchdog_period_time", unsupported()),
        ]
    }

    fn json_of(fields: &[(String, Value)], key: &str) -> String {
        fields.iter().find(|(k, _)| k == key).unwrap().1.to_json()
    }

    #[test]
    fn a_locked_service_menu_is_reported_as_locked() {
        // The V404 after standby: the four switches and their timers
        // answer unsupported, the slot's power supply still reads.
        let mut fields = compute_module(false);
        explain_compute_module(&mut fields);
        for key in [
            "monitor_control",
            "shutdown_signal",
            "ir_signal",
            "watchdog_enable",
            "power_supply_off_delay",
            "watchdog_start_up_time",
            "watchdog_period_time",
        ] {
            assert!(json_of(&fields, key).contains(r#""locked":true"#), "{key}");
        }
        // Not on the Service Menu: a genuine "unsupported" stays.
        assert!(json_of(&fields, "auto_shutdown").contains("not supported"));
        assert!(json_of(&fields, "power_supply").contains(r#""value":2"#));
    }

    #[test]
    fn timers_of_disabled_switches_are_reported_inactive() {
        // The same display unlocked: Shutdown Signal and the watchdog
        // are disabled, so their timers are unavailable.
        let mut fields = compute_module(true);
        explain_compute_module(&mut fields);
        assert_eq!(
            json_of(&fields, "power_supply_off_delay"),
            r#"{"inactive":true,"text":"Used only while Shutdown Signal is enabled"}"#
        );
        assert!(json_of(&fields, "watchdog_period_time").contains("the watchdog timer"));
        assert!(json_of(&fields, "monitor_control").contains(r#""value":2"#));
        assert!(json_of(&fields, "auto_shutdown").contains("not supported"));
    }

    #[test]
    fn a_timer_of_an_enabled_switch_keeps_its_error() {
        let mut fields = compute_module(true);
        for (key, value) in &mut fields {
            if key == "watchdog_enable" {
                *value = setting(2, 2, Some("Enable"));
            }
        }
        explain_compute_module(&mut fields);
        assert!(json_of(&fields, "watchdog_start_up_time").contains("not supported"));
    }

    #[test]
    fn without_the_power_supply_nothing_is_called_locked() {
        let mut fields = compute_module(false);
        fields[0].1 = Value::error(&Error::NotSupported);
        explain_compute_module(&mut fields);
        assert!(json_of(&fields, "monitor_control").contains("not supported"));
    }

    #[test]
    fn silent_display_fails_fast() {
        let mut m = monitor(Fake::new());
        assert!(matches!(snapshot(&mut m), Err(Error::Timeout)));
    }

    #[test]
    fn unsupported_fields_are_reported_not_fatal() {
        // Power answers, the model is not supported, then the display
        // goes quiet: the snapshot keeps what it has and stops there.
        let mut m = monitor(
            Fake::new()
                .command(b"01D6", b"0200D60000040001")
                .command(b"C217", b"BE")
                .command(b"C217", b"BE"),
        );
        let snap = snapshot(&mut m).unwrap();
        let Value::Map(entries) = &snap else {
            panic!("not a map")
        };
        assert_eq!(entries[0], ("power".into(), text("on")));
        let model = &entries.iter().find(|(k, _)| k == "model").unwrap().1;
        assert!(model.to_json().contains("not supported"));
        let last = &entries.last().unwrap();
        assert_eq!(last.0, "incomplete");
        assert!(last.1.to_json().contains("serial_number"));
        assert!(snap.to_json().starts_with("{\"power\":\"on\""));
    }

    #[test]
    fn snapshot_budget_stops_a_retry_and_keeps_completed_fields() {
        use std::time::Duration;

        let mut m = monitor(
            Fake::new()
                .command(b"01D6", b"0200D60000040001")
                .command(b"C217", b"BE"),
        );
        m.set_retry_delay(Duration::from_secs(2));
        // Use the same scope as snapshot(), with a shorter budget.
        let report = m
            .within(Duration::from_secs(1), collect_snapshot)
            .unwrap()
            .to_json();
        assert!(report.contains(r#""power":"on""#));
        assert!(report.contains(r#""incomplete":"stopped at model:"#));
        assert_eq!(m.into_transport().sent.len(), 2);
    }

    #[test]
    fn a_cancelled_snapshot_stops_before_its_next_command() {
        use crate::CancelToken;

        // Power and model answer; the token is raised while the model
        // is read, so the serial number is never asked for.
        let token = CancelToken::new();
        let raised = token.clone();
        let mut m = monitor(
            Fake::new()
                .command(b"01D6", b"0200D60000040001")
                .command(b"C217", b"C3174D34333100")
                .on_send(move |sent| {
                    if sent == 2 {
                        raised.cancel();
                    }
                }),
        );
        m.set_cancel_token(Some(token));
        assert!(matches!(snapshot(&mut m), Err(Error::Cancelled)));
        assert_eq!(m.into_transport().sent.len(), 2);
    }

    #[test]
    fn a_cancelled_token_stops_the_first_command() {
        let token = crate::CancelToken::new();
        token.cancel();
        let mut m = monitor(Fake::new());
        m.set_cancel_token(Some(token));
        assert!(matches!(m.power_status_read(), Err(Error::Cancelled)));
        assert_eq!(m.into_transport().sent.len(), 0);
    }

    #[test]
    fn cancelling_wakes_a_retry_wait() {
        use std::time::{Duration, Instant};

        let token = crate::CancelToken::new();
        let raised = token.clone();
        // The model read gets a NULL message, so the monitor waits to
        // retry; cancelling during that wait ends it early.
        let mut m = monitor(
            Fake::new()
                .command(b"01D6", b"0200D60000040001")
                .command(b"C217", b"BE"),
        );
        m.set_retry_delay(Duration::from_secs(5));
        m.set_cancel_token(Some(token));
        let canceller = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(100));
            raised.cancel();
        });
        let started = Instant::now();
        assert!(matches!(snapshot(&mut m), Err(Error::Cancelled)));
        assert!(started.elapsed() < Duration::from_secs(2));
        canceller.join().unwrap();
    }

    #[test]
    fn json_escapes() {
        assert_eq!(
            Value::map([("a", text("x\"\\\n\u{1}")), ("b", Value::Float(f64::NAN))]).to_json(),
            r#"{"a":"x\"\\\n\u0001","b":null}"#
        );
    }
}
