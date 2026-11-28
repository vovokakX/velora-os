//! The network manager without the hardware (no_std + alloc, tested on
//! the host): Wi-Fi state, scanning, connecting with a password, saved
//! networks, airplane mode, and the text of `/dev/netctl` that the panel
//! and Settings read and write.
//!
//! A Wi-Fi card is a [`Radio`]. [`FakeRadio`] has made-up networks for
//! testing the interface (QEMU has no Wi-Fi); a real driver would be
//! another `Radio`.
//!
//! `/dev/netctl`, reading: one record per line, fields split by tabs:
//!
//! ```text
//! wired  PRESENT  IP  PREFIX  GATEWAY  DNS  MAC
//! wifi   STATE  SSID  DEVICE  FAKE
//! airplane  0|1
//! net    SIGNAL  SECURE  SAVED  SSID        (one per network found)
//! saved  SSID                                (one per saved network)
//! error  KIND                                (the last failure)
//! ```
//!
//! Writing, one command per line: `scan`, `connect<TAB>SSID<TAB>PASSWORD`
//! (an empty password uses the saved one), `disconnect`,
//! `forget<TAB>SSID`, `airplane<TAB>0|1`, `fake<TAB>0|1`. A line without
//! tabs may use a space after the command (`fake 1`, `connect Cafe Guest`).

#![cfg_attr(not(test), no_std)]

extern crate alloc;

use alloc::boxed::Box;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::fmt::Write;

/// A Wi-Fi network found by a scan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Network {
    pub ssid: String,
    /// 0..=100.
    pub signal: u8,
    /// Needs a password (WPA2-Personal); open otherwise.
    pub secure: bool,
}

/// Why connecting failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    /// The password was not accepted (or is not 8..=63 characters).
    BadPassword,
    /// The network is out of range.
    NotFound,
    /// The card cannot do it (NOT IMPLEMENTED parts of a real driver).
    Unsupported,
    NoDevice,
    Airplane,
}

impl Failure {
    pub fn key(self) -> &'static str {
        match self {
            Failure::BadPassword => "password",
            Failure::NotFound => "not-found",
            Failure::Unsupported => "unsupported",
            Failure::NoDevice => "no-device",
            Failure::Airplane => "airplane",
        }
    }

    pub fn from_key(s: &str) -> Option<Failure> {
        Some(match s {
            "password" => Failure::BadPassword,
            "not-found" => Failure::NotFound,
            "unsupported" => Failure::Unsupported,
            "no-device" => Failure::NoDevice,
            "airplane" => Failure::Airplane,
            _ => return None,
        })
    }
}

/// A Wi-Fi card.
pub trait Radio: Send {
    /// The card's name for the user.
    fn name(&self) -> &str;
    fn scan(&mut self) -> Result<Vec<Network>, Failure>;
    fn connect(&mut self, net: &Network, password: &str) -> Result<(), Failure>;
    fn disconnect(&mut self);
    /// Made-up networks (the test mode).
    fn fake(&self) -> bool {
        false
    }
}

/// Networks for testing the interface. Passwords: `Velora Home` —
/// `velora123`, `Lumi Office` — `lumi2026`; `Cafe Guest` and `Library`
/// are open; `Neighbour 5G` accepts no password.
pub struct FakeRadio {
    nets: Vec<(Network, Option<&'static str>)>,
}

impl Default for FakeRadio {
    fn default() -> Self {
        let n = |ssid: &str, signal: u8, pw: Option<&'static str>| {
            (
                Network {
                    ssid: ssid.to_string(),
                    signal,
                    secure: pw.is_some(),
                },
                pw,
            )
        };
        FakeRadio {
            nets: alloc::vec![
                n("Velora Home", 92, Some("velora123")),
                n("Lumi Office", 74, Some("lumi2026")),
                n("Cafe Guest", 58, None),
                n("Neighbour 5G", 31, Some("\u{0}")),
                n("Library", 14, None),
            ],
        }
    }
}

impl Radio for FakeRadio {
    fn name(&self) -> &str {
        "Velora test Wi-Fi"
    }

    fn scan(&mut self) -> Result<Vec<Network>, Failure> {
        Ok(self.nets.iter().map(|n| n.0.clone()).collect())
    }

    fn connect(&mut self, net: &Network, password: &str) -> Result<(), Failure> {
        let Some((_, pw)) = self.nets.iter().find(|n| n.0.ssid == net.ssid) else {
            return Err(Failure::NotFound);
        };
        match pw {
            None => Ok(()),
            Some(p) if *p == password => Ok(()),
            Some(_) => Err(Failure::BadPassword),
        }
    }

    fn disconnect(&mut self) {}

    fn fake(&self) -> bool {
        true
    }
}

/// The Wi-Fi connection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WifiState {
    /// No Wi-Fi card.
    None,
    /// Airplane mode: the radio is off.
    Off,
    Disconnected,
    Connected(String),
}

impl WifiState {
    fn key(&self) -> &'static str {
        match self {
            WifiState::None => "none",
            WifiState::Off => "off",
            WifiState::Disconnected => "disconnected",
            WifiState::Connected(_) => "connected",
        }
    }
}

/// The wired card's state, from the network stack.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Wired {
    pub present: bool,
    pub ip: Option<[u8; 4]>,
    pub prefix: u8,
    pub gateway: [u8; 4],
    pub dns: [u8; 4],
    pub mac: [u8; 6],
}

/// Everything `/dev/netctl` shows, as a program reads it back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Status {
    pub wired: Wired,
    pub wifi: WifiState,
    pub device: String,
    pub fake: bool,
    pub airplane: bool,
    pub networks: Vec<(Network, bool)>,
    pub saved: Vec<String>,
    pub error: Option<Failure>,
}

impl Default for Status {
    fn default() -> Self {
        Status {
            wired: Wired::default(),
            wifi: WifiState::None,
            device: String::new(),
            fake: false,
            airplane: false,
            networks: Vec::new(),
            saved: Vec::new(),
            error: None,
        }
    }
}

fn ip_text(ip: [u8; 4]) -> String {
    alloc::format!("{}.{}.{}.{}", ip[0], ip[1], ip[2], ip[3])
}

fn parse_ip(s: &str) -> Option<[u8; 4]> {
    let mut out = [0u8; 4];
    let mut parts = s.split('.');
    for b in out.iter_mut() {
        *b = parts.next()?.parse().ok()?;
    }
    parts.next().is_none().then_some(out)
}

/// A name that fits in the text protocol: 1..=32 bytes, no tabs or line
/// breaks.
pub fn valid_ssid(s: &str) -> bool {
    !s.is_empty() && s.len() <= 32 && !s.contains(['\t', '\n', '\r'])
}

impl Status {
    pub fn parse(text: &str) -> Status {
        let mut st = Status::default();
        for line in text.lines() {
            let f: Vec<&str> = line.split('\t').collect();
            match f.as_slice() {
                ["wired", present, ip, prefix, gw, dns, mac] => {
                    let mut m = [0u8; 6];
                    for (b, h) in m.iter_mut().zip(mac.split(':')) {
                        *b = u8::from_str_radix(h, 16).unwrap_or(0);
                    }
                    st.wired = Wired {
                        present: *present == "1",
                        ip: parse_ip(ip),
                        prefix: prefix.parse().unwrap_or(0),
                        gateway: parse_ip(gw).unwrap_or_default(),
                        dns: parse_ip(dns).unwrap_or_default(),
                        mac: m,
                    };
                }
                ["wifi", state, ssid, device, fake] => {
                    st.wifi = match *state {
                        "off" => WifiState::Off,
                        "disconnected" => WifiState::Disconnected,
                        "connected" => WifiState::Connected(ssid.to_string()),
                        _ => WifiState::None,
                    };
                    st.device = device.to_string();
                    st.fake = *fake == "1";
                }
                ["airplane", v] => st.airplane = *v == "1",
                ["net", signal, secure, saved, ssid] => st.networks.push((
                    Network {
                        ssid: ssid.to_string(),
                        signal: signal.parse().unwrap_or(0),
                        secure: *secure == "1",
                    },
                    *saved == "1",
                )),
                ["saved", ssid] => st.saved.push(ssid.to_string()),
                ["error", kind] => st.error = Failure::from_key(kind),
                _ => {}
            }
        }
        st
    }
}

pub struct Manager {
    radio: Option<Box<dyn Radio>>,
    /// The real card while the fake one is in use.
    real: Option<Box<dyn Radio>>,
    pub airplane: bool,
    pub state: WifiState,
    pub networks: Vec<Network>,
    /// Saved networks: name and password (empty for open ones).
    pub saved: Vec<(String, String)>,
    pub error: Option<Failure>,
    /// The saved networks changed and should be written to disk.
    pub dirty: bool,
}

impl Manager {
    pub fn new(radio: Option<Box<dyn Radio>>) -> Manager {
        let state = if radio.is_some() {
            WifiState::Disconnected
        } else {
            WifiState::None
        };
        Manager {
            radio,
            real: None,
            airplane: false,
            state,
            networks: Vec::new(),
            saved: Vec::new(),
            error: None,
            dirty: false,
        }
    }

    fn has_radio(&self) -> bool {
        self.radio.is_some()
    }

    /// Scans; with a saved network in range and nothing connected, joins
    /// the strongest one (as at start-up).
    pub fn scan(&mut self) {
        if self.airplane {
            self.networks.clear();
            return;
        }
        let Some(r) = self.radio.as_mut() else {
            return;
        };
        match r.scan() {
            Ok(mut n) => {
                n.sort_by_key(|x| core::cmp::Reverse(x.signal));
                self.networks = n;
            }
            Err(e) => self.error = Some(e),
        }
    }

    /// Joins a saved network in range, the strongest first.
    pub fn auto_connect(&mut self) {
        if self.state != WifiState::Disconnected {
            return;
        }
        let known: Vec<(String, String)> = self
            .networks
            .iter()
            .filter_map(|n| self.saved.iter().find(|s| s.0 == n.ssid).cloned())
            .collect();
        for (ssid, pw) in known {
            if self.connect(&ssid, &pw).is_ok() {
                return;
            }
        }
    }

    pub fn connect(&mut self, ssid: &str, password: &str) -> Result<(), Failure> {
        let r = self.try_connect(ssid, password);
        self.error = r.err();
        r
    }

    fn try_connect(&mut self, ssid: &str, password: &str) -> Result<(), Failure> {
        if self.airplane {
            return Err(Failure::Airplane);
        }
        if !self.has_radio() {
            return Err(Failure::NoDevice);
        }
        let net = self
            .networks
            .iter()
            .find(|n| n.ssid == ssid)
            .cloned()
            .ok_or(Failure::NotFound)?;
        let saved = self.saved.iter().find(|s| s.0 == ssid).map(|s| s.1.clone());
        let pw = if password.is_empty() {
            saved.unwrap_or_default()
        } else {
            String::from(password)
        };
        if net.secure && !(8..=63).contains(&pw.chars().count()) {
            return Err(Failure::BadPassword);
        }
        let r = self.radio.as_mut().unwrap();
        if let WifiState::Connected(_) = self.state {
            r.disconnect();
            self.state = WifiState::Disconnected;
        }
        r.connect(&net, &pw)?;
        self.state = WifiState::Connected(net.ssid.clone());
        let entry = (
            net.ssid.clone(),
            if net.secure { pw } else { String::new() },
        );
        match self.saved.iter_mut().find(|s| s.0 == net.ssid) {
            Some(s) if *s == entry => {}
            Some(s) => {
                *s = entry;
                self.dirty = true;
            }
            None => {
                self.saved.push(entry);
                self.dirty = true;
            }
        }
        Ok(())
    }

    pub fn disconnect(&mut self) {
        if let WifiState::Connected(_) = self.state {
            if let Some(r) = self.radio.as_mut() {
                r.disconnect();
            }
            self.state = WifiState::Disconnected;
        }
    }

    /// Forgets a saved network (and leaves it if connected).
    pub fn forget(&mut self, ssid: &str) {
        if self.state == WifiState::Connected(String::from(ssid)) {
            self.disconnect();
        }
        let before = self.saved.len();
        self.saved.retain(|s| s.0 != ssid);
        self.dirty |= self.saved.len() != before;
    }

    pub fn set_airplane(&mut self, on: bool) {
        if on == self.airplane {
            return;
        }
        self.airplane = on;
        if on {
            self.disconnect();
            self.networks.clear();
            if self.has_radio() {
                self.state = WifiState::Off;
            }
        } else {
            if self.has_radio() {
                self.state = WifiState::Disconnected;
            }
            self.scan();
            self.auto_connect();
        }
    }

    /// Uses the made-up networks (true) or the real card again.
    pub fn set_fake(&mut self, on: bool) {
        let is_fake = self.radio.as_ref().is_some_and(|r| r.fake());
        if on == is_fake {
            return;
        }
        self.disconnect();
        if on {
            self.real = self.radio.take();
            self.radio = Some(Box::new(FakeRadio::default()));
        } else {
            self.radio = self.real.take();
        }
        self.networks.clear();
        self.state = match (&self.radio, self.airplane) {
            (None, _) => WifiState::None,
            (Some(_), true) => WifiState::Off,
            (Some(_), false) => WifiState::Disconnected,
        };
        self.scan();
    }

    /// Runs the commands in `text`; the first failure is returned.
    pub fn command(&mut self, text: &str) -> Result<(), Failure> {
        let mut result = Ok(());
        for line in text.lines().filter(|l| !l.trim().is_empty()) {
            // Fields are split by tabs; a line without tabs may use one
            // space after the command (`fake 1`, `connect Cafe Guest`).
            let f: Vec<&str> = if line.contains('\t') {
                line.split('\t').collect()
            } else {
                match line.trim().split_once(' ') {
                    Some((c, rest)) => alloc::vec![c, rest],
                    None => alloc::vec![line.trim()],
                }
            };
            let r = match f.as_slice() {
                ["scan"] => {
                    self.scan();
                    Ok(())
                }
                ["connect", ssid] => self.connect(ssid, ""),
                ["connect", ssid, pw] => self.connect(ssid, pw),
                ["disconnect"] => {
                    self.disconnect();
                    Ok(())
                }
                ["forget", ssid] => {
                    self.forget(ssid);
                    Ok(())
                }
                ["airplane", v] => {
                    self.set_airplane(*v == "1");
                    Ok(())
                }
                ["fake", v] => {
                    self.set_fake(*v == "1");
                    Ok(())
                }
                _ => Err(Failure::Unsupported),
            };
            if result.is_ok() {
                result = r;
            }
        }
        result
    }

    /// The text of `/dev/netctl` (passwords are never shown).
    pub fn status_text(&self, wired: &Wired) -> String {
        let mut s = String::new();
        let m = wired.mac;
        let _ = writeln!(
            s,
            "wired\t{}\t{}\t{}\t{}\t{}\t{:02x}:{:02x}:{:02x}:{:02x}:{:02x}:{:02x}",
            wired.present as u8,
            wired.ip.map(ip_text).unwrap_or_default(),
            wired.prefix,
            ip_text(wired.gateway),
            ip_text(wired.dns),
            m[0],
            m[1],
            m[2],
            m[3],
            m[4],
            m[5]
        );
        let ssid = match &self.state {
            WifiState::Connected(s) => s.as_str(),
            _ => "",
        };
        let (device, fake) = self
            .radio
            .as_ref()
            .map_or(("", false), |r| (r.name(), r.fake()));
        let _ = writeln!(
            s,
            "wifi\t{}\t{}\t{}\t{}",
            self.state.key(),
            ssid,
            device,
            fake as u8
        );
        let _ = writeln!(s, "airplane\t{}", self.airplane as u8);
        for n in &self.networks {
            let saved = self.saved.iter().any(|x| x.0 == n.ssid);
            let _ = writeln!(
                s,
                "net\t{}\t{}\t{}\t{}",
                n.signal, n.secure as u8, saved as u8, n.ssid
            );
        }
        for (ssid, _) in &self.saved {
            let _ = writeln!(s, "saved\t{}", ssid);
        }
        if let Some(e) = self.error {
            let _ = writeln!(s, "error\t{}", e.key());
        }
        s
    }

    /// The saved networks as a file: `SSID<TAB>PASSWORD` per line.
    pub fn saved_file(&self) -> String {
        let mut s = String::new();
        for (ssid, pw) in &self.saved {
            let _ = writeln!(s, "{}\t{}", ssid, pw);
        }
        s
    }

    /// Reads the saved networks from [`Manager::saved_file`]'s text.
    pub fn load_saved(&mut self, text: &str) {
        self.saved = text
            .lines()
            .filter_map(|l| {
                let (ssid, pw) = l.split_once('\t').unwrap_or((l, ""));
                valid_ssid(ssid).then(|| (String::from(ssid), String::from(pw)))
            })
            .collect();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake() -> Manager {
        let mut m = Manager::new(Some(Box::new(FakeRadio::default())));
        m.scan();
        m
    }

    #[test]
    fn connecting_saving_forgetting_and_airplane_mode() {
        let mut m = fake();
        assert_eq!(m.networks.len(), 5);
        assert_eq!(m.networks[0].ssid, "Velora Home");
        // A wrong password, then a short one, then the right one.
        assert_eq!(
            m.connect("Velora Home", "wrongpass"),
            Err(Failure::BadPassword)
        );
        assert_eq!(m.connect("Velora Home", "short"), Err(Failure::BadPassword));
        assert_eq!(m.error, Some(Failure::BadPassword));
        assert!(m.saved.is_empty());
        m.connect("Velora Home", "velora123").unwrap();
        assert_eq!(m.state, WifiState::Connected("Velora Home".into()));
        assert!(m.dirty && m.error.is_none());
        // An open network needs no password and replaces the connection.
        m.command("connect\tCafe Guest\t\n").unwrap();
        assert_eq!(m.state, WifiState::Connected("Cafe Guest".into()));
        // The saved password is used when none is given.
        m.command("connect\tVelora Home").unwrap();
        assert_eq!(m.saved.len(), 2);
        // The text never shows passwords and reads back.
        let wired = Wired {
            present: true,
            ip: Some([10, 0, 2, 15]),
            prefix: 24,
            gateway: [10, 0, 2, 2],
            dns: [10, 0, 2, 3],
            mac: [0x52, 0x54, 0, 0x12, 0x34, 0x56],
        };
        let text = m.status_text(&wired);
        assert!(!text.contains("velora123"), "{}", text);
        let st = Status::parse(&text);
        assert_eq!(st.wired, wired);
        assert_eq!(st.wifi, WifiState::Connected("Velora Home".into()));
        assert!(st.fake);
        assert_eq!(st.networks.len(), 5);
        assert!(st.networks[0].1 && st.networks[0].0.secure);
        assert_eq!(st.saved, vec!["Velora Home", "Cafe Guest"]);
        // The saved file comes back after a restart, and auto-joins.
        let file = m.saved_file();
        let mut m2 = fake();
        m2.load_saved(&file);
        m2.auto_connect();
        assert_eq!(m2.state, WifiState::Connected("Velora Home".into()));
        // Airplane mode: off, no networks, no connecting; back on joins.
        m2.command("airplane\t1").unwrap();
        assert_eq!(m2.state, WifiState::Off);
        assert!(m2.networks.is_empty());
        assert_eq!(m2.connect("Cafe Guest", ""), Err(Failure::Airplane));
        m2.command("airplane\t0").unwrap();
        assert_eq!(m2.state, WifiState::Connected("Velora Home".into()));
        // Forget leaves the network.
        m2.command("forget\tVelora Home").unwrap();
        assert_eq!(m2.state, WifiState::Disconnected);
        assert_eq!(m2.saved.len(), 1);
    }

    #[test]
    fn no_card_and_the_test_mode() {
        let mut m = Manager::new(None);
        m.scan();
        assert_eq!(m.state, WifiState::None);
        assert_eq!(
            m.command("connect\tVelora Home\tvelora123"),
            Err(Failure::NoDevice)
        );
        assert_eq!(m.command("bogus"), Err(Failure::Unsupported));
        m.command("fake 1").unwrap();
        assert_eq!(m.state, WifiState::Disconnected);
        m.command("connect Cafe Guest\n").unwrap();
        assert_eq!(m.state, WifiState::Connected("Cafe Guest".into()));
        assert_eq!(m.networks.len(), 5);
        m.command("connect\tLumi Office\tlumi2026").unwrap();
        m.command("fake\t0").unwrap();
        assert_eq!(m.state, WifiState::None);
        assert!(m.networks.is_empty());
        let st = Status::parse(&m.status_text(&Wired::default()));
        assert_eq!((st.wifi, st.fake), (WifiState::None, false));
    }
}
