//! The network window of the panel, as in Windows: the wired connection,
//! the Wi-Fi networks with their signal and a lock on protected ones,
//! connecting with a password, Disconnect, Forget, airplane mode. It
//! reads and writes the network manager through the host
//! (`/dev/netctl`, [`velora_netman`]).

use crate::apps::tr;
use crate::desktop::{Desktop, PopKind};
use crate::host::Host;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use velora_netman::{Failure, Network, Status, WifiState};
use velora_ui::Rect;
use velora_ui::canvas::{Canvas, FX, fade, lerp};
use velora_ui::icons::{self, Icon};
use velora_ui::text::{Fonts, Weight};
use velora_ui::ui::Key;

/// Networks shown at most.
const MAX_NETS: usize = 6;

/// Parts of the network window that take clicks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NetHit {
    Row(usize),
    Field,
    Connect,
    Disconnect,
    Forget,
    Airplane,
}

/// What the network window shows, from the manager's status.
pub(crate) struct NetView<'a> {
    st: &'a Status,
}

impl NetView<'_> {
    fn nets(&self) -> &[(Network, bool)] {
        let n = self.st.networks.len().min(MAX_NETS);
        &self.st.networks[..n]
    }

    fn connected(&self, ssid: &str) -> bool {
        self.st.wifi == WifiState::Connected(String::from(ssid))
    }
}

/// The message for a failure.
fn failure_text(ru: bool, f: Failure) -> &'static str {
    match f {
        Failure::BadPassword => tr(ru, "Неверный пароль", "Wrong password"),
        Failure::NotFound => tr(ru, "Сеть вне зоны действия", "The network is out of range"),
        Failure::Unsupported => tr(
            ru,
            "Драйвер Wi-Fi этого пока не умеет",
            "The Wi-Fi driver cannot do this yet",
        ),
        Failure::NoDevice => tr(ru, "Нет адаптера Wi-Fi", "No Wi-Fi adapter"),
        Failure::Airplane => tr(ru, "Включён режим «в самолёте»", "Airplane mode is on"),
    }
}

impl Desktop {
    /// Reads the network manager again; a change is drawn.
    pub(crate) fn refresh_netctl(&mut self, host: &mut dyn Host) {
        let st = host.netctl();
        if st == self.netst {
            return;
        }
        self.netst = st;
        let r = self.panel_rect();
        self.add_damage(r);
        if self.popover.is_some() {
            let p = self.popover_rect();
            self.add_damage(p.inset(-self.s(30)));
        }
    }

    fn net_cmd(&mut self, host: &mut dyn Host, cmd: &str) {
        host.net_command(cmd);
        self.refresh_netctl(host);
        // The popover may change size: the old area too.
        let p = self.popover_rect();
        self.add_damage(p.inset(-self.s(60)));
    }

    /// The height of the network window.
    pub(crate) fn net_pop_height(&self) -> i32 {
        self.net_layout(Rect::new(0, 0, self.s(340), 0))
            .last()
            .map_or(self.s(132), |(_, r)| r.bottom() + self.s(10))
    }

    /// Clickable parts, in window coordinates when `r` is the window.
    pub(crate) fn net_layout(&self, r: Rect) -> Vec<(NetHit, Rect)> {
        let s = |d| self.s(d);
        let mut v = Vec::new();
        let Some(st) = self.netst.as_ref() else {
            return v;
        };
        let view = NetView { st };
        let mut y = r.y + s(156);
        match st.wifi {
            WifiState::None | WifiState::Off => y += s(44),
            _ if view.nets().is_empty() => y += s(44),
            _ => {
                for (i, (n, saved)) in view.nets().iter().enumerate() {
                    let row = Rect::new(r.x + s(10), y, r.w - s(20), s(44));
                    v.push((NetHit::Row(i), row));
                    y += s(44);
                    if self.net_sel.as_deref() == Some(n.ssid.as_str()) {
                        let bh = s(32);
                        let by = y + s(2);
                        let right = r.right() - s(20);
                        if view.connected(&n.ssid) {
                            let bw = s(118);
                            v.push((NetHit::Forget, Rect::new(right - bw, by, bw, bh)));
                            v.push((
                                NetHit::Disconnect,
                                Rect::new(right - 2 * bw - s(8), by, bw, bh),
                            ));
                        } else {
                            let bw = s(118);
                            v.push((NetHit::Connect, Rect::new(right - bw, by, bw, bh)));
                            if n.secure && !saved {
                                let fx = r.x + s(52);
                                v.push((
                                    NetHit::Field,
                                    Rect::new(fx, by, right - bw - s(8) - fx, bh),
                                ));
                            } else if *saved {
                                v.push((
                                    NetHit::Forget,
                                    Rect::new(right - 2 * bw - s(8), by, bw, bh),
                                ));
                            }
                        }
                        y += bh + s(8);
                        if st.error.is_some() {
                            y += s(22);
                        }
                    }
                }
            }
        }
        if st.wifi != WifiState::None {
            v.push((
                NetHit::Airplane,
                Rect::new(r.x + s(10), y + s(8), r.w - s(20), s(44)),
            ));
        }
        v
    }

    /// A click in the network window.
    pub(crate) fn net_click(&mut self, x: i32, y: i32, host: &mut dyn Host) {
        let r = self.popover_rect();
        let Some(hit) = self
            .net_layout(r)
            .into_iter()
            .find(|(_, hr)| hr.contains(x, y))
            .map(|h| h.0)
        else {
            return;
        };
        let Some(st) = self.netst.clone() else {
            return;
        };
        let sel = self.net_sel.clone();
        match hit {
            NetHit::Row(i) => {
                let ssid = st.networks[i].0.ssid.clone();
                self.net_sel = if sel.as_deref() == Some(ssid.as_str()) {
                    None
                } else {
                    Some(ssid)
                };
                self.net_pass.clear();
                // A new choice starts without the old failure.
                if let Some(e) = st.error
                    && e != Failure::Unsupported
                {
                    self.netst.as_mut().unwrap().error = None;
                }
            }
            NetHit::Field => {}
            NetHit::Connect => self.net_connect(host),
            NetHit::Disconnect => self.net_cmd(host, "disconnect\n"),
            NetHit::Forget => {
                if let Some(ssid) = sel {
                    self.net_cmd(host, &format!("forget\t{}\n", ssid));
                }
            }
            NetHit::Airplane => {
                let cmd = format!("airplane\t{}\n", !st.airplane as u8);
                self.net_cmd(host, &cmd);
            }
        }
        let p = self.popover_rect();
        self.add_damage(p.inset(-self.s(60)));
    }

    fn net_connect(&mut self, host: &mut dyn Host) {
        let Some(ssid) = self.net_sel.clone() else {
            return;
        };
        let pass = core::mem::take(&mut self.net_pass);
        self.net_cmd(host, &format!("connect\t{}\t{}\n", ssid, pass));
        if self.netst.as_ref().is_some_and(|s| s.error.is_none()) {
            self.net_sel = None;
            host.log(&format!("lumi: wifi connected to {}", ssid));
        }
    }

    /// The Wi-Fi rows of the open network window (for tests).
    pub fn network_rows(&self) -> Vec<Rect> {
        let r = self.popover_rect();
        self.net_layout(r)
            .into_iter()
            .filter(|h| matches!(h.0, NetHit::Row(_)))
            .map(|h| h.1)
            .collect()
    }

    /// A button of the open network window: `connect`, `disconnect`,
    /// `forget`, `airplane` or `field` (for tests).
    pub fn network_button(&self, name: &str) -> Option<Rect> {
        let want = match name {
            "connect" => NetHit::Connect,
            "disconnect" => NetHit::Disconnect,
            "forget" => NetHit::Forget,
            "airplane" => NetHit::Airplane,
            "field" => NetHit::Field,
            _ => return None,
        };
        let r = self.popover_rect();
        self.net_layout(r)
            .into_iter()
            .find(|h| h.0 == want)
            .map(|h| h.1)
    }

    /// Typing the password; true if the key was taken.
    pub(crate) fn net_key(&mut self, key: Key, host: &mut dyn Host) -> bool {
        if !self
            .popover
            .as_ref()
            .is_some_and(|p| p.kind == PopKind::Network && !p.closing)
        {
            return false;
        }
        let r = self.popover_rect();
        let field = self.net_layout(r).iter().any(|h| h.0 == NetHit::Field);
        let taken = match key {
            Key::Char(c) if field && self.net_pass.chars().count() < 63 => {
                self.net_pass.push(c);
                true
            }
            Key::Space if field && self.net_pass.chars().count() < 63 => {
                self.net_pass.push(' ');
                true
            }
            Key::Backspace if field => {
                self.net_pass.pop();
                true
            }
            Key::Enter if self.net_sel.is_some() => {
                self.net_connect(host);
                true
            }
            _ => false,
        };
        if taken {
            let p = self.popover_rect();
            self.add_damage(p.inset(-self.s(30)));
        }
        taken
    }

    /// Wi-Fi bars: the Network icon faint, its lower part by `signal`.
    /// `colors` are the lit and the faint parts.
    fn wifi_bars(&self, c: &mut Canvas, at: (i32, i32, i32), signal: u8, colors: (u32, u32)) {
        let ((x, y, size), (on, off)) = (at, colors);
        icons::draw(c, Icon::Network, x, y, size, off, 0);
        let level = match signal {
            0..=24 => 1,
            25..=49 => 2,
            50..=74 => 3,
            _ => 4,
        };
        // The arcs grow from the dot at the bottom: show `level` of four.
        let h = size * (4 + level * 5) / 24;
        let old = c.set_clip(c.clip().intersect(Rect::new(x, y + size - h, size, h)));
        icons::draw(c, Icon::Network, x, y, size, on, 0);
        c.set_clip(old);
    }

    /// The panel icon of the network item.
    pub(crate) fn draw_net_icon(&self, c: &mut Canvas, x: i32, y: i32, size: i32, alpha: u32) {
        let t = self.theme;
        let col = fade(t.text_dim, alpha as u8);
        let faint = fade(t.text_faint, (alpha * 160 / 255) as u8);
        if let Some(st) = self.netst.as_ref() {
            if st.airplane {
                icons::draw(c, Icon::Plane, x, y, size, col, 0);
                return;
            }
            if let WifiState::Connected(ssid) = &st.wifi {
                let sig = st
                    .networks
                    .iter()
                    .find(|n| &n.0.ssid == ssid)
                    .map_or(100, |n| n.0.signal);
                self.wifi_bars(c, (x, y, size), sig, (col, faint));
                return;
            }
        }
        if self.net.ip.is_some() {
            icons::draw(c, Icon::Ethernet, x, y, size, col, 0);
            return;
        }
        icons::draw(c, Icon::Network, x, y, size, faint, 0);
        c.line(
            x + self.s(3),
            y + self.s(3),
            x + size - self.s(3),
            y + size - self.s(3),
            FX * 3 / 2,
            col,
        );
    }

    pub(crate) fn draw_net_pop(
        &mut self,
        c: &mut Canvas,
        fonts: &mut Fonts,
        r: Rect,
        al: &dyn Fn(u32) -> u32,
    ) {
        let t = self.theme;
        let ru = self.ru();
        let s = |d| self.s(d);
        let x = r.x + s(22);
        fonts.draw(
            c,
            Weight::SemiBold,
            self.px(16),
            x,
            r.y + s(40),
            tr(ru, "Сеть", "Network"),
            al(t.text),
        );
        let label = |c: &mut Canvas, fonts: &mut Fonts, y: i32, text: &str| {
            fonts.draw(c, Weight::Medium, self.px(12), x, y, text, al(t.text_dim));
        };
        // Wired.
        label(c, fonts, r.y + s(70), tr(ru, "Проводная сеть", "Wired"));
        let wired = self
            .netst
            .as_ref()
            .map(|s| s.wired.clone())
            .unwrap_or_default();
        let (l1, l2) = match (wired.present || self.net.present, wired.ip.or(self.net.ip)) {
            (_, Some(ip)) => (
                String::from(tr(ru, "Подключено", "Connected")),
                format!(
                    "{} {}.{}.{}.{}",
                    tr(ru, "Адрес", "Address"),
                    ip[0],
                    ip[1],
                    ip[2],
                    ip[3]
                ),
            ),
            (true, None) => (
                String::from(tr(ru, "Нет подключения", "Not connected")),
                String::from(tr(ru, "Адрес не получен (DHCP)", "No address from DHCP")),
            ),
            (false, None) => (
                String::from(tr(ru, "Сетевая карта не найдена", "No network card")),
                String::from(tr(
                    ru,
                    "Поддерживаются virtio-net и e1000",
                    "virtio-net and e1000 are supported",
                )),
            ),
        };
        let isz = s(20);
        icons::draw(c, Icon::Ethernet, x, r.y + s(90), isz, al(t.text_dim), 0);
        fonts.draw(
            c,
            Weight::Medium,
            self.px(14),
            x + s(34),
            r.y + s(98),
            &l1,
            al(t.text),
        );
        fonts.draw(
            c,
            Weight::Regular,
            self.px(12),
            x + s(34),
            r.y + s(116),
            &l2,
            al(t.text_dim),
        );
        // Wi-Fi.
        let Some(st) = self.netst.clone() else {
            return;
        };
        label(c, fonts, r.y + s(148), "Wi-Fi");
        let dev = if st.fake {
            String::from(tr(ru, "тестовый режим", "test mode"))
        } else {
            st.device.clone()
        };
        let px12 = self.px(12);
        let dw = fonts.measure(Weight::Regular, px12, &dev);
        fonts.draw(
            c,
            Weight::Regular,
            px12,
            r.right() - s(22) - dw,
            r.y + s(148),
            &dev,
            al(t.text_faint),
        );
        let layout = self.net_layout(r);
        let msg_y = r.y + s(184);
        match st.wifi {
            WifiState::None => {
                fonts.draw(
                    c,
                    Weight::Regular,
                    self.px(13),
                    x,
                    msg_y,
                    tr(ru, "Адаптер Wi-Fi не найден", "No Wi-Fi adapter found"),
                    al(t.text_dim),
                );
            }
            WifiState::Off => {
                fonts.draw(
                    c,
                    Weight::Regular,
                    self.px(13),
                    x,
                    msg_y,
                    tr(
                        ru,
                        "Wi-Fi выключен: режим «в самолёте»",
                        "Wi-Fi is off: airplane mode",
                    ),
                    al(t.text_dim),
                );
            }
            _ if st.networks.is_empty() => {
                let text = match st.error {
                    Some(e) => failure_text(ru, e),
                    None => tr(ru, "Сети не найдены", "No networks found"),
                };
                fonts.draw(
                    c,
                    Weight::Regular,
                    self.px(13),
                    x,
                    msg_y,
                    text,
                    al(t.text_dim),
                );
            }
            _ => {}
        }
        let view = NetView { st: &st };
        for (hit, hr) in &layout {
            match *hit {
                NetHit::Row(i) => {
                    let (n, saved) = &view.nets()[i];
                    let sel = self.net_sel.as_deref() == Some(n.ssid.as_str());
                    let conn = view.connected(&n.ssid);
                    if sel || conn {
                        let bg = if conn {
                            lerp(t.selected, t.accent, 46)
                        } else {
                            t.field
                        };
                        c.fill_rrect(*hr, s(10), al(bg));
                    }
                    let isz = s(20);
                    self.wifi_bars(
                        c,
                        (hr.x + s(12), hr.center_y() - isz / 2, isz),
                        n.signal,
                        (al(t.text), al(fade(t.text_faint, 110))),
                    );
                    let px = self.px(14);
                    let ty = if conn || *saved {
                        hr.y + s(19)
                    } else {
                        hr.center_y()
                    };
                    if conn || *saved {
                        fonts.draw(
                            c,
                            Weight::Medium,
                            px,
                            hr.x + s(44),
                            ty + s(4),
                            &n.ssid,
                            al(t.text),
                        );
                        let sub = if conn {
                            tr(ru, "Подключено", "Connected")
                        } else {
                            tr(ru, "Сохранена", "Saved")
                        };
                        fonts.draw(
                            c,
                            Weight::Regular,
                            self.px(11),
                            hr.x + s(44),
                            hr.y + s(37),
                            sub,
                            al(t.text_dim),
                        );
                    } else {
                        fonts.draw_centered_y(
                            c,
                            Weight::Medium,
                            px,
                            hr.x + s(44),
                            ty,
                            &n.ssid,
                            al(t.text),
                        );
                    }
                    if n.secure {
                        let lsz = s(14);
                        icons::draw(
                            c,
                            Icon::Lock,
                            hr.right() - s(28),
                            hr.center_y() - lsz / 2,
                            lsz,
                            al(t.text_dim),
                            0,
                        );
                    }
                    if sel && let Some(e) = st.error {
                        let ey = layout
                            .iter()
                            .filter(|h| {
                                matches!(h.0, NetHit::Connect | NetHit::Disconnect | NetHit::Forget)
                            })
                            .map(|h| h.1.bottom())
                            .max()
                            .unwrap_or(hr.bottom());
                        fonts.draw(
                            c,
                            Weight::Medium,
                            self.px(12),
                            hr.x + s(44),
                            ey + s(17),
                            failure_text(ru, e),
                            al(t.error),
                        );
                    }
                }
                NetHit::Field => {
                    c.fill_rrect(*hr, s(8), al(t.field));
                    c.stroke_rrect_fx(*hr, s(8), FX, al(t.accent));
                    let px = self.px(14);
                    let (text, col) = if self.net_pass.is_empty() {
                        (String::from(tr(ru, "Пароль", "Password")), t.text_faint)
                    } else {
                        (self.net_pass.chars().map(|_| '•').collect(), t.text)
                    };
                    fonts.draw_centered_y(
                        c,
                        Weight::Regular,
                        px,
                        hr.x + s(10),
                        hr.center_y(),
                        &text,
                        al(col),
                    );
                    let tw = if self.net_pass.is_empty() {
                        0
                    } else {
                        fonts.measure(Weight::Regular, px, &text)
                    };
                    c.fill_rect(
                        Rect::new(hr.x + s(11) + tw, hr.y + s(8), s(1).max(1), hr.h - s(16)),
                        al(t.text),
                    );
                }
                NetHit::Connect | NetHit::Disconnect | NetHit::Forget => {
                    let (label, primary) = match hit {
                        NetHit::Connect => (tr(ru, "Подключиться", "Connect"), true),
                        NetHit::Disconnect => (tr(ru, "Отключиться", "Disconnect"), false),
                        _ => (tr(ru, "Забыть", "Forget"), false),
                    };
                    c.fill_rrect(
                        *hr,
                        hr.h / 2,
                        al(if primary { t.accent } else { t.field_hover }),
                    );
                    let px = self.px(13);
                    let w = fonts.measure(Weight::Medium, px, label);
                    fonts.draw_centered_y(
                        c,
                        Weight::Medium,
                        px,
                        hr.center_x() - w / 2,
                        hr.center_y(),
                        label,
                        al(if primary { t.on_accent } else { t.text }),
                    );
                }
                NetHit::Airplane => {
                    c.fill_rect(
                        Rect::new(hr.x + s(6), hr.y - s(4), hr.w - s(12), 1),
                        al(fade(t.window_border, 255)),
                    );
                    let isz = s(18);
                    icons::draw(
                        c,
                        Icon::Plane,
                        hr.x + s(12),
                        hr.center_y() - isz / 2,
                        isz,
                        al(t.text_dim),
                        0,
                    );
                    fonts.draw_centered_y(
                        c,
                        Weight::Medium,
                        self.px(14),
                        hr.x + s(44),
                        hr.center_y(),
                        tr(ru, "Режим «в самолёте»", "Airplane mode"),
                        al(t.text),
                    );
                    // A switch.
                    let sw = Rect::new(hr.right() - s(54), hr.center_y() - s(11), s(42), s(22));
                    c.fill_rrect(
                        sw,
                        sw.h / 2,
                        al(if st.airplane { t.accent } else { t.field_hover }),
                    );
                    let kx = if st.airplane {
                        sw.right() - s(11)
                    } else {
                        sw.x + s(11)
                    };
                    c.fill_circle(
                        kx,
                        sw.center_y(),
                        s(8),
                        al(if st.airplane { t.on_accent } else { t.text }),
                    );
                }
            }
        }
    }
}
