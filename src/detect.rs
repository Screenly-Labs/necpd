//! Find the UART that links a Compute Module to the display around it.
//!
//! Sharp/NEC displays with a Raspberry Pi Compute Module slot wire the
//! module's GPIO 14/15 (UART0 TX/RX) to the display's control input
//! (the CM3 and CM4 setup guides agree on this). Which Linux tty that is
//! depends on the module and the boot config:
//!
//! - **CM1**: the PL011, `/dev/ttyAMA0`.
//! - **CM3/CM3+** (P/V xx4 displays): the mini UART, `/dev/ttyS0`, which
//!   needs `enable_uart=1`, `dtoverlay=uart1` and `core_freq=250` so its
//!   baud rate does not follow the core clock.
//! - **CM4** (M/MA/ME/P xx1/xx5 displays): `enable_uart=1`; GPIO 14/15 is
//!   the mini UART (`ttyS0`) on modules with wireless (the PL011 goes to
//!   Bluetooth) and the PL011 (`ttyAMA0`) without, or with `disable-bt`.
//!
//! Rather than guess from the model, this follows the device tree. Each
//! tty in `/sys/class/tty` links back to its device-tree node, and the
//! node's `pinctrl-0` names the pin groups it muxes, so the one UART
//! whose pins include GPIO 14/15 is the one wired to the display (method
//! `"pinctrl"`). The `serial0` alias is not enough on its own: a CM3 has
//! no Bluetooth, so `enable_uart=1` keeps `serial0` on the PL011
//! (`ttyAMA0`) while the `dtoverlay=uart1` its guide requires moves GPIO
//! 14/15 to the mini UART (`ttyS0`), and the alias then names a UART
//! that is connected to nothing. The alias (method `"device-tree"`) is
//! used only when no single UART claims both pins, and the model only
//! picks a fallback when neither can be read. The guides mention no I2C/DDC
//! link to the display, so there is nothing to detect there.

use std::fs;
use std::path::{Path, PathBuf};

/// A Raspberry Pi Compute Module generation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComputeModule {
    /// First-generation Compute Module.
    Cm1,
    /// Compute Module 3 or 3+.
    Cm3,
    /// Compute Module 4.
    Cm4,
    /// A newer module neither guide covers (e.g. CM5).
    Other(u8),
}

impl ComputeModule {
    /// From `/proc/device-tree/model`, e.g. "Raspberry Pi Compute Module
    /// 4 Rev 1.0" or "Raspberry Pi Compute Module 3 Plus Rev 1.0".
    #[must_use]
    pub fn from_model(model: &str) -> Option<Self> {
        let rest = model.split("Compute Module").nth(1)?;
        let generation = rest
            .split_whitespace()
            .next()
            .and_then(|w| w.parse::<u8>().ok());
        Some(match generation {
            None | Some(1) => ComputeModule::Cm1,
            Some(3) => ComputeModule::Cm3,
            Some(4) => ComputeModule::Cm4,
            Some(n) => ComputeModule::Other(n),
        })
    }

    #[must_use]
    /// The Compute Module generation label.
    pub fn name(self) -> String {
        match self {
            ComputeModule::Cm1 => "CM1".into(),
            ComputeModule::Cm3 => "CM3".into(),
            ComputeModule::Cm4 => "CM4".into(),
            ComputeModule::Other(n) => format!("CM{n}"),
        }
    }

    /// The tty a setup guide names for this module, used only when the
    /// device tree cannot be read.
    #[must_use]
    pub fn default_tty(self) -> Option<&'static str> {
        match self {
            ComputeModule::Cm1 => Some("ttyAMA0"),
            ComputeModule::Cm3 => Some("ttyS0"),
            // Either UART, depending on the module variant: no safe guess,
            // and sending NEC frames to the Bluetooth chip is not harmless.
            ComputeModule::Cm4 | ComputeModule::Other(_) => None,
        }
    }
}

/// What was found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Detection {
    /// The device-tree model string, if readable.
    pub model: Option<String>,
    /// Detected Compute Module generation, when recognized.
    pub compute_module: Option<ComputeModule>,
    /// The tty wired to GPIO 14/15, when it exists.
    pub serial_port: Option<PathBuf>,
    /// How `serial_port` was chosen: `"pinctrl"`, `"device-tree"`,
    /// `"serial0"` or `"model-default"`.
    pub method: Option<&'static str>,
    /// Boot configuration problems worth telling the operator about.
    pub warnings: Vec<String>,
}

fn read_trimmed(path: &Path) -> Option<String> {
    let raw = fs::read(path).ok()?;
    let end = raw.iter().position(|&b| b == 0).unwrap_or(raw.len());
    let s = String::from_utf8_lossy(&raw[..end]).trim().to_string();
    (!s.is_empty()).then_some(s)
}

/// Detect against the real filesystem.
#[must_use]
pub fn detect() -> Detection {
    detect_in(Path::new("/"))
}

/// Detect with every path below `root` (for tests).
#[must_use]
pub fn detect_in(root: &Path) -> Detection {
    let model = read_trimmed(&root.join("proc/device-tree/model"));
    let compute_module = model.as_deref().and_then(ComputeModule::from_model);
    if compute_module.is_none() {
        return Detection {
            model,
            compute_module,
            serial_port: None,
            method: None,
            warnings: Vec::new(),
        };
    }
    let mut warnings = Vec::new();

    let mut found = uart_from_pinctrl(root)
        .map(|p| (p, "pinctrl"))
        .or_else(|| uart_from_device_tree(root).map(|p| (p, "device-tree")));
    if found.is_none() {
        let serial0 = root.join("dev/serial0");
        if serial0.exists() {
            found = Some((serial0, "serial0"));
        }
    }
    if found.is_none()
        && let Some(tty) = compute_module.and_then(ComputeModule::default_tty)
    {
        let path = root.join("dev").join(tty);
        if path.exists() {
            found = Some((path, "model-default"));
        }
    }

    if let Some(cmdline) = read_trimmed(&root.join("proc/cmdline")) {
        let tty = found
            .as_ref()
            .and_then(|(p, _)| p.file_name())
            .map(|n| n.to_string_lossy().into_owned());
        for arg in cmdline.split_whitespace() {
            let Some(console) = arg.strip_prefix("console=") else {
                continue;
            };
            let device = console.split(',').next().unwrap_or_default();
            if device == "serial0" || Some(device) == tty.as_deref() {
                warnings.push(format!(
                    "the kernel console is on the display's UART ({arg} in cmdline.txt); \
                     remove it, as the setup guides require"
                ));
            }
        }
    }
    if found.is_none() {
        warnings.push(
            "no UART on GPIO 14/15: add enable_uart=1 to config.txt \
             (CM3 also needs dtoverlay=uart1 and core_freq=250)"
                .into(),
        );
    }

    let (serial_port, method) = match found {
        Some((path, method)) => (Some(path), Some(method)),
        None => (None, None),
    };
    Detection {
        model,
        compute_module,
        serial_port,
        method,
        warnings,
    }
}

/// GPIO lines of the display's UART on every Compute Module.
const DISPLAY_UART_PINS: [u32; 2] = [14, 15];

/// The device-tree path (relative to `/proc/device-tree`) a tty's
/// `of_node` link points at, e.g. `soc/serial@7e215040`.
fn tty_of_node(tty_dir: &Path) -> Option<String> {
    let node = fs::read_link(tty_dir.join("device/of_node")).ok()?;
    // The link is relative (../../../firmware/devicetree/base/soc/...).
    let node = node.to_string_lossy().into_owned();
    let (_, tail) = node.split_once("devicetree/base/")?;
    Some(tail.trim_end_matches('/').to_string())
}

/// A device-tree property as big-endian 32-bit cells.
fn read_cells(path: &Path) -> Option<Vec<u32>> {
    let raw = fs::read(path).ok()?;
    if raw.is_empty() || raw.len() % 4 != 0 {
        return None;
    }
    Some(
        raw.as_chunks::<4>()
            .0
            .iter()
            .map(|c| u32::from_be_bytes(*c))
            .collect(),
    )
}

/// The node below `dir` whose `phandle` is `handle`. Pin groups sit a
/// few levels down (`soc/gpio@7e200000/uart1-gpio14`); the walk is
/// bounded so a malformed tree cannot make it run away, and does not
/// follow symlinks out of the tree.
fn find_phandle(dir: &Path, handle: u32, depth: u8) -> Option<PathBuf> {
    if read_cells(&dir.join("phandle")).as_deref() == Some(&[handle]) {
        return Some(dir.to_path_buf());
    }
    if depth == 0 {
        return None;
    }
    for entry in fs::read_dir(dir).ok()?.flatten() {
        if entry.file_type().is_ok_and(|t| t.is_dir())
            && let Some(found) = find_phandle(&entry.path(), handle, depth - 1)
        {
            return Some(found);
        }
    }
    None
}

/// The GPIO lines a pin-group node muxes: `brcm,pins` cells on the
/// BCM283x/BCM2711, or generic `pins` strings (`"gpio14"`) elsewhere.
fn group_pins(node: &Path) -> Vec<u32> {
    if let Some(cells) = read_cells(&node.join("brcm,pins")) {
        return cells;
    }
    let Ok(raw) = fs::read(node.join("pins")) else {
        return Vec::new();
    };
    raw.split(|&b| b == 0)
        .filter_map(|name| {
            std::str::from_utf8(name)
                .ok()?
                .strip_prefix("gpio")?
                .parse()
                .ok()
        })
        .collect()
}

/// Whether a device-tree node is enabled (`status` absent, `okay` or `ok`).
fn node_enabled(node: &Path) -> bool {
    read_trimmed(&node.join("status")).is_none_or(|s| s == "okay" || s == "ok")
}

/// The `/dev` node of the one enabled UART whose default pin
/// configuration muxes GPIO 14/15, or `None` when none or several do.
fn uart_from_pinctrl(root: &Path) -> Option<PathBuf> {
    let dt = root.join("proc/device-tree");
    let mut matches = Vec::new();
    for entry in fs::read_dir(root.join("sys/class/tty")).ok()?.flatten() {
        let Some(node) = tty_of_node(&entry.path()) else {
            continue;
        };
        let node = dt.join(node);
        if !node_enabled(&node) {
            continue;
        }
        let Some(groups) = read_cells(&node.join("pinctrl-0")) else {
            continue;
        };
        let pins: Vec<u32> = groups
            .iter()
            .filter_map(|&g| find_phandle(&dt, g, 6))
            .flat_map(|group| group_pins(&group))
            .collect();
        if DISPLAY_UART_PINS.iter().all(|p| pins.contains(p)) {
            let dev = root.join("dev").join(entry.file_name());
            if dev.exists() {
                matches.push(dev);
            }
        }
    }
    match <[PathBuf; 1]>::try_from(matches) {
        Ok([dev]) => Some(dev),
        Err(_) => None,
    }
}

/// The `/dev` node of the tty whose device-tree node is `serial0`.
fn uart_from_device_tree(root: &Path) -> Option<PathBuf> {
    let alias = read_trimmed(&root.join("proc/device-tree/aliases/serial0"))?;
    let alias = alias.trim_start_matches('/');
    for entry in fs::read_dir(root.join("sys/class/tty")).ok()?.flatten() {
        if tty_of_node(&entry.path()).as_deref() == Some(alias) {
            let dev = root.join("dev").join(entry.file_name());
            if dev.exists() {
                return Some(dev);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::symlink;

    use super::*;

    #[test]
    fn parses_models() {
        assert_eq!(
            ComputeModule::from_model("Raspberry Pi Compute Module 4 Rev 1.0"),
            Some(ComputeModule::Cm4)
        );
        assert_eq!(
            ComputeModule::from_model("Raspberry Pi Compute Module 3 Plus Rev 1.0"),
            Some(ComputeModule::Cm3)
        );
        assert_eq!(
            ComputeModule::from_model("Raspberry Pi Compute Module Rev 1.0"),
            Some(ComputeModule::Cm1)
        );
        assert_eq!(
            ComputeModule::from_model("Raspberry Pi Compute Module 5 Rev 1.0"),
            Some(ComputeModule::Other(5))
        );
        assert_eq!(
            ComputeModule::from_model("Raspberry Pi 4 Model B Rev 1.4"),
            None
        );
    }

    fn board(
        model: &str,
        alias: Option<&str>,
        ttys: &[(&str, &str)],
        cmdline: &str,
    ) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join("proc/device-tree/aliases")).unwrap();
        fs::create_dir_all(root.join("dev")).unwrap();
        fs::write(root.join("proc/device-tree/model"), format!("{model}\0")).unwrap();
        fs::write(root.join("proc/cmdline"), cmdline).unwrap();
        if let Some(alias) = alias {
            fs::write(
                root.join("proc/device-tree/aliases/serial0"),
                format!("{alias}\0"),
            )
            .unwrap();
        }
        for (tty, node) in ttys {
            let dev = root.join("sys/class/tty").join(tty).join("device");
            fs::create_dir_all(&dev).unwrap();
            symlink(
                format!("../../../../firmware/devicetree/base{node}"),
                dev.join("of_node"),
            )
            .unwrap();
            fs::write(root.join("dev").join(tty), "").unwrap();
        }
        dir
    }

    #[test]
    fn cm4_with_wireless_uses_the_mini_uart() {
        let dir = board(
            "Raspberry Pi Compute Module 4 Rev 1.0",
            Some("/soc/serial@7e215040"),
            &[
                ("ttyAMA0", "/soc/serial@7e201000"),
                ("ttyS0", "/soc/serial@7e215040"),
            ],
            "console=tty1 root=/dev/mmcblk0p2",
        );
        let d = detect_in(dir.path());
        assert_eq!(d.compute_module, Some(ComputeModule::Cm4));
        assert_eq!(d.serial_port, Some(dir.path().join("dev/ttyS0")));
        assert_eq!(d.method, Some("device-tree"));
        assert_eq!(d.warnings, Vec::<String>::new());
    }

    #[test]
    fn cm4_without_bluetooth_uses_the_pl011() {
        let dir = board(
            "Raspberry Pi Compute Module 4 Rev 1.0",
            Some("/soc/serial@7e201000"),
            &[
                ("ttyAMA0", "/soc/serial@7e201000"),
                ("ttyS0", "/soc/serial@7e215040"),
            ],
            "",
        );
        assert_eq!(
            detect_in(dir.path()).serial_port,
            Some(dir.path().join("dev/ttyAMA0"))
        );
    }

    #[test]
    fn cm3_falls_back_to_the_guide_default() {
        let dir = board(
            "Raspberry Pi Compute Module 3 Plus Rev 1.0",
            None,
            &[("ttyS0", "/x")],
            "",
        );
        let d = detect_in(dir.path());
        assert_eq!(d.serial_port, Some(dir.path().join("dev/ttyS0")));
        assert_eq!(d.method, Some("model-default"));
    }

    #[test]
    fn cm4_without_alias_does_not_guess() {
        let dir = board(
            "Raspberry Pi Compute Module 4 Rev 1.0",
            None,
            &[("ttyAMA0", "/x")],
            "",
        );
        let d = detect_in(dir.path());
        assert_eq!(d.serial_port, None);
        assert_eq!(d.warnings.len(), 1);
    }

    #[test]
    fn warns_about_a_console_on_the_uart() {
        let dir = board(
            "Raspberry Pi Compute Module 3 Rev 1.0",
            Some("/soc/serial@7e215040"),
            &[("ttyS0", "/soc/serial@7e215040")],
            "console=serial0,115200 console=tty1",
        );
        let d = detect_in(dir.path());
        assert_eq!(d.warnings.len(), 1);
        assert!(d.warnings[0].contains("console=serial0,115200"));
    }

    fn cells(values: &[u32]) -> Vec<u8> {
        values.iter().flat_map(|v| v.to_be_bytes()).collect()
    }

    /// A pin group under the GPIO controller, as the firmware lays it out.
    fn pin_group(root: &Path, name: &str, phandle: u32, pins: &[u32]) {
        let dir = root.join("proc/device-tree/soc/gpio@7e200000").join(name);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("phandle"), cells(&[phandle])).unwrap();
        fs::write(dir.join("brcm,pins"), cells(pins)).unwrap();
    }

    /// A UART node with a status and, optionally, a `pinctrl-0`.
    fn uart_node(root: &Path, node: &str, status: &str, pinctrl: &[u32]) {
        let dir = root
            .join("proc/device-tree")
            .join(node.trim_start_matches('/'));
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("status"), format!("{status}\0")).unwrap();
        if !pinctrl.is_empty() {
            fs::write(dir.join("pinctrl-0"), cells(pinctrl)).unwrap();
        }
    }

    /// A CM3 as the P/V xx4 guide sets it up (`enable_uart=1`,
    /// `dtoverlay=uart1`): `serial0` stays on the PL011, which has no
    /// pins, while the overlay muxes GPIO 14/15 to the mini UART.
    fn cm3_with_uart1_overlay() -> tempfile::TempDir {
        let dir = board(
            "Raspberry Pi Compute Module 3 Rev 1.0",
            Some("/soc/serial@7e201000"),
            &[
                ("ttyAMA0", "/soc/serial@7e201000"),
                ("ttyS0", "/soc/serial@7e215040"),
            ],
            "console=tty3 root=PARTUUID=d3a4d6d8-02",
        );
        let root = dir.path();
        pin_group(root, "uart0-gpio14", 0x53, &[14, 15]);
        pin_group(root, "uart1-gpio14", 0x59, &[14, 15]);
        pin_group(root, "uart1_ovl_pins", 0x91, &[14, 15]);
        uart_node(root, "/soc/serial@7e201000", "okay", &[]);
        uart_node(root, "/soc/serial@7e215040", "okay", &[0x91]);
        dir
    }

    #[test]
    fn cm3_follows_the_pins_not_the_serial0_alias() {
        let dir = cm3_with_uart1_overlay();
        let d = detect_in(dir.path());
        assert_eq!(d.serial_port, Some(dir.path().join("dev/ttyS0")));
        assert_eq!(d.method, Some("pinctrl"));
        assert_eq!(d.warnings, Vec::<String>::new());
    }

    #[test]
    fn a_disabled_uart_does_not_claim_the_pins() {
        let dir = cm3_with_uart1_overlay();
        uart_node(dir.path(), "/soc/serial@7e215040", "disabled", &[0x91]);
        let d = detect_in(dir.path());
        assert_eq!(d.serial_port, Some(dir.path().join("dev/ttyAMA0")));
        assert_eq!(d.method, Some("device-tree"));
    }

    #[test]
    fn two_uarts_on_the_pins_fall_back_to_the_alias() {
        let dir = cm3_with_uart1_overlay();
        uart_node(dir.path(), "/soc/serial@7e201000", "okay", &[0x53]);
        let d = detect_in(dir.path());
        assert_eq!(d.serial_port, Some(dir.path().join("dev/ttyAMA0")));
        assert_eq!(d.method, Some("device-tree"));
    }

    #[test]
    fn a_uart_on_other_pins_is_not_the_display() {
        let dir = cm3_with_uart1_overlay();
        let root = dir.path();
        pin_group(root, "uart1-gpio40", 0x5b, &[40, 41]);
        uart_node(root, "/soc/serial@7e215040", "okay", &[0x5b]);
        let d = detect_in(root);
        assert_eq!(d.serial_port, Some(root.join("dev/ttyAMA0")));
        assert_eq!(d.method, Some("device-tree"));
    }

    #[test]
    fn not_a_compute_module() {
        let dir = board(
            "Raspberry Pi 4 Model B Rev 1.4",
            Some("/soc/serial@7e215040"),
            &[("ttyS0", "/soc/serial@7e215040")],
            "console=serial0,115200",
        );
        symlink("ttyS0", dir.path().join("dev/serial0")).unwrap();
        let d = detect_in(dir.path());
        assert_eq!(d.compute_module, None);
        assert_eq!(d.serial_port, None);
        assert_eq!(d.warnings, Vec::<String>::new());
    }
}
