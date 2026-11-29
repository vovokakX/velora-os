//! The desktop on a system in memory: logging in, the app menu, windows,
//! the switcher, settings; and frames drawn by changed areas must equal
//! a full redraw. Needs the fonts in build/fonts (tools/fetch-fonts.sh).

use velora_lumi::apps::{AppId, Assets};
use velora_lumi::config::Config;
use velora_lumi::desktop::{Desktop, Mode};
use velora_lumi::fake::FakeHost;
use velora_ui::image::{Picture, Pointer};
use velora_ui::text::Fonts;
use velora_ui::ui::{Key, Modifier, mods};
use velora_ui::{Canvas, Event};

struct Run {
    d: Desktop,
    c: Canvas,
    f: Fonts,
    h: FakeHost,
}

impl Run {
    fn new(w: i32, h: i32) -> Run {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
        let read = |p: &str| std::fs::read(format!("{}/{}", root, p)).expect(p);
        let mut f = Fonts::new(
            &read("build/fonts/Inter-Regular.ttf"),
            &read("build/fonts/Inter-Medium.ttf"),
            &read("build/fonts/Inter-SemiBold.ttf"),
        )
        .unwrap();
        f.add_mono(&read("build/fonts/JetBrainsMono-Regular.ttf"))
            .unwrap();
        let p = |n: &str| Pointer::from_png(&read(&format!("assets/cursors/{}.png", n))).unwrap();
        let assets = Assets {
            logo: Picture::from_png_on_background(&read("assets/velora-logo.png")).unwrap(),
            pointers: [p("classic"), p("blade"), p("drop")],
        };
        let mut host = FakeHost::new();
        host.term_output = b"user@velora:~$ ".to_vec();
        let d = Desktop::new(w, h, Config::default(), assets, &mut host);
        Run {
            d,
            c: Canvas::new(w as usize, h as usize),
            f,
            h: host,
        }
    }

    fn step(&mut self, ev: &[Event]) {
        self.h.now += 16;
        self.d.frame(ev, &mut self.c, &mut self.f, &mut self.h);
    }

    fn wait(&mut self, ms: u64) {
        for _ in 0..ms / 16 {
            self.step(&[]);
        }
    }

    fn typed(&mut self, s: &str) {
        for ch in s.chars() {
            self.step(&[Event::Key {
                key: Key::Char(ch),
                shift: false,
            }]);
        }
    }

    fn key(&mut self, k: Key) {
        self.step(&[Event::Key {
            key: k,
            shift: false,
        }]);
    }

    fn login(&mut self) {
        self.wait(50);
        self.typed("velora");
        self.key(Key::Enter);
        self.wait(1500);
        assert_eq!(self.d.mode, Mode::Session);
    }

    fn titles(&self) -> Vec<String> {
        self.d.window_titles()
    }
}

#[test]
fn login_menu_windows_and_settings() {
    let mut r = Run::new(1280, 720);
    // A wrong password keeps the login screen.
    r.wait(50);
    r.typed("nope");
    r.key(Key::Enter);
    r.wait(100);
    assert_eq!(r.d.mode, Mode::Login);
    assert!(r.h.log.iter().any(|l| l == "lumi: login failed"));
    r.login();
    assert_eq!(r.h.logged_in.as_deref(), Some("user"));
    // Super alone opens the app menu; typing finds the terminal.
    let sup = |down| Event::Modifier {
        key: Modifier::Super,
        down,
        mods: if down { mods::SUPER } else { 0 },
    };
    r.step(&[sup(true)]);
    r.step(&[sup(false)]);
    r.wait(300);
    r.typed("терм");
    r.key(Key::Enter);
    r.wait(400);
    assert_eq!(r.titles(), vec!["Терминал"]);
    assert_eq!(r.h.terms.len(), 1, "the terminal started a program");
    // Typing goes to the terminal's program.
    r.typed("ls");
    r.key(Key::Enter);
    r.wait(50);
    assert_eq!(r.h.terms[0].borrow().written, b"ls\n");
    // Ctrl+C is the control character.
    r.step(&[Event::Chord {
        key: Key::Char('c'),
        mods: mods::CTRL,
    }]);
    assert_eq!(r.h.terms[0].borrow().written.last(), Some(&3));
    // A second window, then Alt+Tab back to the terminal.
    r.d.launch(AppId::Files, &mut r.h, &mut r.f);
    r.wait(300);
    assert_eq!(r.d.focused_title().as_deref(), Some("Домашняя папка"));
    r.step(&[Event::Chord {
        key: Key::Tab,
        mods: mods::ALT,
    }]);
    r.wait(100);
    r.step(&[Event::Modifier {
        key: Modifier::Alt,
        down: false,
        mods: 0,
    }]);
    r.wait(100);
    assert_eq!(r.d.focused_title().as_deref(), Some("Терминал"));
    // Alt+F4 closes it and ends its program.
    r.step(&[Event::Chord {
        key: Key::F(4),
        mods: mods::ALT,
    }]);
    r.wait(400);
    assert_eq!(r.titles(), vec!["Домашняя папка"]);
    assert!(r.h.terms[0].borrow().killed);
    // New settings are saved in the user's file.
    let mut cfg = r.d.cfg.clone();
    cfg.theme = 1;
    cfg.wallpaper = String::from("aurora");
    r.d.apply_config(cfg, &mut r.h, true);
    r.wait(500);
    let saved =
        r.h.files
            .get("/home/user/.config/lumi/settings.conf")
            .cloned()
            .flatten()
            .unwrap();
    let text = String::from_utf8(saved).unwrap();
    assert!(
        text.contains("theme=velora-light\n") && text.contains("wallpaper=aurora\n"),
        "{}",
        text
    );
}

#[test]
fn changed_areas_match_a_full_redraw() {
    let mut r = Run::new(1024, 640);
    r.login();
    r.d.launch(AppId::Terminal, &mut r.h, &mut r.f);
    r.wait(300);
    r.d.launch(AppId::Settings, &mut r.h, &mut r.f);
    r.wait(300);
    // Drag the settings window by its title bar and hover the panel.
    let title = r.d.window_rect_of("Настройки").unwrap();
    let (x, y) = (title.x + title.w / 3, title.y + 15);
    r.step(&[Event::MouseMove { x, y }]);
    r.step(&[Event::MouseButton { down: true }]);
    for i in 1..10 {
        r.step(&[Event::MouseMove {
            x: x - i * 17,
            y: y + i * 9,
        }]);
    }
    r.step(&[Event::MouseButton { down: false }]);
    r.step(&[Event::MouseMove { x: 512, y: 610 }]);
    r.wait(1200);
    let incremental = r.c.pixels.clone();
    r.d.damage_all();
    r.step(&[]);
    let diff = incremental
        .iter()
        .zip(&r.c.pixels)
        .filter(|(a, b)| a != b)
        .count();
    assert_eq!(diff, 0, "{} pixels differ from a full redraw", diff);
}

/// Two desktops get the same input; one draws only the changed areas,
/// the other everything. They must be equal after every frame, also in
/// the middle of animations (frames of a closing window left behind
/// were "ghosts" on the desktop).
struct Pair {
    a: Run,
    b: Run,
    frame: u32,
}

impl Pair {
    fn step(&mut self, ev: &[Event]) {
        self.a.step(ev);
        self.b.d.damage_all();
        self.b.step(ev);
        self.frame += 1;
        let diff = self
            .a
            .c
            .pixels
            .iter()
            .zip(&self.b.c.pixels)
            .filter(|(x, y)| x != y)
            .count();
        assert_eq!(diff, 0, "frame {}: {} pixels differ", self.frame, diff);
    }

    fn wait(&mut self, ms: u64) {
        for _ in 0..ms / 16 {
            self.step(&[]);
        }
    }

    fn launch(&mut self, app: AppId) {
        self.a.d.launch(app, &mut self.a.h, &mut self.a.f);
        self.b.d.launch(app, &mut self.b.h, &mut self.b.f);
    }
}

#[test]
fn every_frame_of_window_animations_matches_a_full_redraw() {
    let mut p = Pair {
        a: Run::new(1024, 640),
        b: Run::new(1024, 640),
        frame: 0,
    };
    p.a.login();
    p.b.login();
    let chord = |key: Key, m: u8| Event::Chord { key, mods: m };
    for app in [AppId::Terminal, AppId::Settings, AppId::Files] {
        p.launch(app);
        p.wait(100);
    }
    p.wait(300);
    for (key, m) in [
        (Key::Left, mods::SUPER),
        (Key::Up, mods::SUPER),
        (Key::Down, mods::SUPER),
        (Key::Right, mods::SUPER),
        (Key::Down, mods::SUPER),
        (Key::Down, mods::SUPER),
        (Key::F(4), mods::ALT),
    ] {
        p.step(&[chord(key, m)]);
        p.wait(120);
    }
    p.wait(300);
    // Drag the top window, then close it with Alt+F4.
    let top = p.a.d.focused_title().unwrap();
    let r = p.a.d.window_rect_of(&top).unwrap();
    let (x, y) = (r.x + r.w / 3, r.y + 12);
    p.step(&[Event::MouseMove { x, y }]);
    p.step(&[Event::MouseButton { down: true }]);
    for i in 1..12 {
        p.step(&[Event::MouseMove {
            x: x + i * 23,
            y: y + i * 11,
        }]);
    }
    p.step(&[Event::MouseButton { down: false }]);
    p.step(&[chord(Key::F(4), mods::ALT)]);
    p.wait(400);
    assert_eq!(p.a.titles().len(), 1);
}

/// A program in a terminal window crashes: its window closes, the crash
/// is logged with its reason, the rest of the desktop goes on.
#[test]
fn a_crashing_program_closes_only_its_window() {
    let mut r = Run::new(1024, 640);
    r.login();
    r.d.launch(AppId::Terminal, &mut r.h, &mut r.f);
    r.d.launch(AppId::Files, &mut r.h, &mut r.f);
    r.wait(300);
    assert_eq!(r.titles().len(), 2);
    // 128 + 14: a page fault.
    r.h.terms[0].borrow_mut().exit = Some(142);
    // At rest Lumi draws no more frames: the frame that reads the end
    // must already close the window.
    r.step(&[]);
    assert_eq!(r.titles(), vec!["Домашняя папка"]);
    r.wait(400);
    assert_eq!(r.titles(), vec!["Домашняя папка"]);
    assert!(
        r.h.log.iter().any(|l| l
            == "lumi: program ended in Терминал (status 142, crashed: exception 14: page fault)"),
        "{:?}",
        r.h.log
    );
    // Still working: a new terminal opens and takes input.
    r.d.launch(AppId::Terminal, &mut r.h, &mut r.f);
    r.wait(300);
    r.typed("ok");
    r.wait(50);
    assert_eq!(r.h.terms[1].borrow().written, b"ok");
}

/// The panel's modes: smart hiding (the default) hides it when a window
/// covers it; it comes back at the bottom edge, with Super and while the
/// app menu is open; autohide hides it on an empty desktop; always shown
/// keeps it and the windows out of its place.
#[test]
fn the_panel_hides_and_comes_back() {
    let mut r = Run::new(1280, 720);
    r.login();
    r.wait(800);
    assert!(r.d.panel_visible(), "smart: nothing covers the panel");
    r.d.launch(AppId::Terminal, &mut r.h, &mut r.f);
    r.wait(400);
    r.step(&[Event::MouseMove { x: 640, y: 300 }]);
    r.step(&[Event::Chord {
        key: Key::Up,
        mods: mods::SUPER,
    }]);
    r.wait(300);
    assert!(r.d.panel_visible(), "it waits half a second");
    r.wait(800);
    assert!(!r.d.panel_visible(), "a maximized window covers it");
    assert_eq!(r.d.window_rect_of("Терминал").unwrap().h, 720);
    // The pointer at the bottom edge brings it back; leaving hides it.
    r.step(&[Event::MouseMove { x: 640, y: 715 }]);
    r.wait(400);
    assert!(r.d.panel_visible());
    r.step(&[Event::MouseMove { x: 640, y: 300 }]);
    r.wait(1000);
    assert!(!r.d.panel_visible());
    // Super shows it while held; the app menu keeps it.
    r.step(&[Event::Modifier {
        key: Modifier::Super,
        down: true,
        mods: mods::SUPER,
    }]);
    r.wait(300);
    assert!(r.d.panel_visible());
    r.step(&[Event::Modifier {
        key: Modifier::Super,
        down: false,
        mods: 0,
    }]);
    r.wait(1000);
    assert!(r.d.panel_visible(), "the app menu is open");
    r.key(Key::Escape);
    r.wait(1000);
    assert!(!r.d.panel_visible());
    // Always shown: the maximized window makes room for it.
    let mut cfg = r.d.cfg.clone();
    cfg.panel_mode = velora_lumi::config::PANEL_ALWAYS;
    r.d.apply_config(cfg, &mut r.h, true);
    r.wait(800);
    assert!(r.d.panel_visible());
    assert!(r.d.window_rect_of("Терминал").unwrap().h < 720);
    // Autohide: hidden on an empty desktop too; the pinned order counts.
    let mut cfg = r.d.cfg.clone();
    cfg.panel_mode = velora_lumi::config::PANEL_AUTOHIDE;
    cfg.pinned = vec![String::from("terminal"), String::from("about")];
    r.d.apply_config(cfg, &mut r.h, true);
    r.step(&[Event::Chord {
        key: Key::F(4),
        mods: mods::ALT,
    }]);
    r.wait(1200);
    assert!(r.titles().is_empty());
    assert!(!r.d.panel_visible());
    assert_eq!(r.d.panel_apps(), vec![AppId::Terminal, AppId::About]);
    let saved =
        r.h.files
            .get("/home/user/.config/lumi/settings.conf")
            .cloned()
            .flatten()
            .unwrap();
    let text = String::from_utf8(saved).unwrap();
    assert!(text.contains("panel=autohide\n") && text.contains("pinned=terminal,about\n"));
}

/// The sound window on the panel: the slider sets the volume on the
/// card with a click at the end, mute and another output; the volume is
/// kept in the user's settings.
#[test]
fn the_sound_window_sets_the_volume() {
    let mut r = Run::new(1280, 720);
    r.login();
    r.wait(800);
    let icon = r.d.panel_item_rect("volume").expect("no volume item");
    let (cx, cy) = (icon.center_x(), icon.center_y());
    r.step(&[Event::MouseMove { x: cx, y: cy }]);
    r.step(&[Event::MouseButton { down: true }]);
    r.step(&[Event::MouseButton { down: false }]);
    r.wait(300);
    let (mute, track, rows) = r.d.volume_controls().expect("the sound window is not open");
    assert_eq!(rows.len(), 2, "speakers and headphones");
    // Drag the slider to a quarter, then let go: one click is played.
    let y = track.center_y();
    r.step(&[Event::MouseMove {
        x: track.x + track.w / 2,
        y,
    }]);
    r.step(&[Event::MouseButton { down: true }]);
    r.step(&[Event::MouseMove {
        x: track.x + track.w / 4,
        y,
    }]);
    assert!(r.h.played.is_empty(), "no click while dragging");
    r.step(&[Event::MouseButton { down: false }]);
    let m = r.h.mixer.clone().unwrap();
    assert_eq!((m.volume, m.mute), (25, false));
    assert_eq!(r.h.played.len(), velora_lumi::sound::click().len());
    // Mute, then the headphones.
    r.step(&[Event::MouseMove {
        x: mute.center_x(),
        y: mute.center_y(),
    }]);
    r.step(&[Event::MouseButton { down: true }]);
    r.step(&[Event::MouseButton { down: false }]);
    assert!(r.h.mixer.as_ref().unwrap().mute);
    let row = rows[1];
    r.step(&[Event::MouseMove {
        x: row.center_x(),
        y: row.center_y(),
    }]);
    r.step(&[Event::MouseButton { down: true }]);
    r.step(&[Event::MouseButton { down: false }]);
    assert_eq!(r.h.mixer.as_ref().unwrap().output, 1);
    // The volume and mute are written to the settings file.
    r.wait(600);
    let saved =
        r.h.files
            .get("/home/user/.config/lumi/settings.conf")
            .cloned()
            .flatten();
    let text = String::from_utf8(saved.expect("settings not saved")).unwrap();
    assert!(
        text.contains("volume=25\n") && text.contains("mute=yes\n"),
        "{}",
        text
    );
}

/// The network window with the made-up Wi-Fi networks: a wrong password
/// keeps the network open with the reason, the right one connects and
/// saves it, Forget and airplane mode work from the window.
#[test]
fn the_network_window_connects_to_wifi() {
    let mut r = Run::new(1280, 800);
    r.login();
    r.wait(800);
    let click = |r: &mut Run, x: i32, y: i32| {
        r.step(&[Event::MouseMove { x, y }]);
        r.step(&[Event::MouseButton { down: true }]);
        r.step(&[Event::MouseButton { down: false }]);
    };
    let icon = r.d.panel_item_rect("network").unwrap();
    click(&mut r, icon.center_x(), icon.center_y());
    r.wait(300);
    let rows = r.d.network_rows();
    assert_eq!(rows.len(), 5, "five made-up networks");
    // "Velora Home" with a wrong password.
    click(&mut r, rows[0].center_x(), rows[0].center_y());
    r.typed("wrongpass");
    r.key(Key::Enter);
    let st = r.h.netman.state.clone();
    assert_eq!(st, velora_netman::WifiState::Disconnected);
    assert_eq!(r.h.netman.error, Some(velora_netman::Failure::BadPassword));
    // The right one: connected and saved.
    r.typed("velora123");
    r.key(Key::Enter);
    r.wait(100);
    assert_eq!(
        r.h.netman.state,
        velora_netman::WifiState::Connected("Velora Home".into())
    );
    assert_eq!(r.h.netman.saved.len(), 1);
    // Open it again: Forget leaves and removes it.
    let rows = r.d.network_rows();
    click(&mut r, rows[0].center_x(), rows[0].center_y());
    let forget = r.d.network_button("forget").expect("no Forget button");
    click(&mut r, forget.center_x(), forget.center_y());
    assert_eq!(r.h.netman.state, velora_netman::WifiState::Disconnected);
    assert!(r.h.netman.saved.is_empty());
    // Airplane mode turns Wi-Fi off and the list goes.
    let plane = r.d.network_button("airplane").unwrap();
    click(&mut r, plane.center_x(), plane.center_y());
    assert!(r.h.netman.airplane);
    r.wait(100);
    assert!(r.d.network_rows().is_empty());
}

#[test]
fn the_terminal_shows_kitty_images() {
    let mut r = Run::new(1280, 720);
    // What velofetch sends once the query is answered: a picture that
    // keeps the cursor in place, then text beside it.
    let data = [255u8, 0, 255, 255].repeat(40 * 40);
    let mut out = velora_gfx::kitty::transmit("a=T,f=32,s=40,v=40,C=1,q=2", &data).into_bytes();
    out.extend_from_slice(b"\x1b[8Cvelofetch-text");
    r.h.term_output = out;
    r.login();
    r.step(&[Event::Chord {
        key: Key::Char('t'),
        mods: mods::CTRL | mods::ALT,
    }]);
    r.wait(800);
    assert_eq!(r.titles(), vec!["Терминал"]);
    let cell = r.h.terms[0].borrow().cell;
    let (cw, ch) = cell.expect("the terminal did not tell the program its cell size");
    assert!(cw > 0 && ch > 0);
    assert!(
        r.h.log
            .iter()
            .any(|l| l.starts_with("lumi: terminal image 40x40 pixels")),
        "the image was not logged: {:?}",
        r.h.log
    );
    let magenta =
        r.c.pixels
            .iter()
            .filter(|p| *p & 0xff_ffff == 0xff_00ff)
            .count();
    assert!(
        (40 * 40 * 9 / 10..=40 * 40).contains(&magenta),
        "{} magenta pixels, the 40x40 picture should be there",
        magenta
    );
}

/// Dimming and blur are made when they change, never per frame: at rest
/// with them on nothing is drawn or made again; the dimming slider only
/// dims (no new picture, blur or cross-fade), and the screen still equals
/// a full redraw.
#[test]
fn wallpaper_effects_are_made_once() {
    let mut r = Run::new(1024, 640);
    r.login();
    r.d.launch(AppId::Settings, &mut r.h, &mut r.f);
    r.wait(400);
    let mut cfg = r.d.cfg.clone();
    cfg.wallpaper_dim = 30;
    cfg.wallpaper_blur = 40;
    r.d.apply_config(cfg, &mut r.h, false);
    r.wait(600);
    let builds = r.d.wall_builds;
    let painted = r.d.painted;
    r.wait(2000);
    assert_eq!(r.d.painted, painted, "frames at rest drew something");
    assert_eq!(r.d.wall_builds, builds, "the wallpaper was made at rest");
    // The slider moved over its range: one dimming per step.
    for dim in (0..=80).step_by(5) {
        let mut cfg = r.d.cfg.clone();
        cfg.wallpaper_dim = dim;
        r.d.apply_config(cfg, &mut r.h, false);
        r.step(&[]);
        assert!(!r.d.animating(), "dimming {} started an animation", dim);
    }
    let after = r.d.wall_builds;
    assert_eq!(after[0], builds[0], "the picture was made again");
    assert_eq!(after[1], builds[1], "the blur was made again");
    assert_eq!(after[2], builds[2] + 17);
    // A new blur level makes only the blur again.
    let mut cfg = r.d.cfg.clone();
    cfg.wallpaper_blur = 70;
    r.d.apply_config(cfg, &mut r.h, false);
    r.wait(100);
    assert_eq!(r.d.wall_builds[..2], [after[0], after[1] + 1]);
    let incremental = r.c.pixels.clone();
    r.d.damage_all();
    r.step(&[]);
    let diff = incremental
        .iter()
        .zip(&r.c.pixels)
        .filter(|(a, b)| a != b)
        .count();
    assert_eq!(diff, 0, "{} pixels differ from a full redraw", diff);
}
