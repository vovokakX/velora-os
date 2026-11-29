//! The network manager (`velora_netman`): the wired card from the network
//! stack, Wi-Fi through a [`Radio`] (an Intel card, or made-up networks in
//! the test mode), saved networks in `/etc/velora/wifi.conf` (root only).
//! Programs read and write it as text through `/dev/netctl`.
//!
//! The test mode starts with `velora.wifi=fake` on the kernel command line
//! or with `fake<TAB>1` written to `/dev/netctl`.

use crate::arch::x86_64::cpu;
use crate::sched::{self, Priority, WaitQueue};
use crate::sync::SpinLock;
use crate::{drivers, fs, kok, kwarn};
use alloc::string::String;
use velora_netman::{Manager, Wired};
use velora_vfs::{Cred, Kind};

const SAVED_FILE: &str = "/etc/velora/wifi.conf";

static MANAGER: SpinLock<Option<Manager>> = SpinLock::new(None);
/// Wakes the thread that writes the saved networks.
static WAKE: WaitQueue = WaitQueue::new();

pub fn init() {
    let radio = drivers::iwlwifi::probe();
    let mut m = Manager::new(radio);
    if let Ok(text) = fs::with(|v| v.read_all(SAVED_FILE, &Cred::ROOT)) {
        m.load_saved(&String::from_utf8_lossy(&text));
    }
    if crate::boot::cmdline_has("velora.wifi=fake") {
        m.set_fake(true);
        kok!("wifi: test mode, made-up networks");
    }
    m.scan();
    m.auto_connect();
    *MANAGER.lock() = Some(m);
    sched::spawn_kernel("netman", saver_thread, 0, Priority::Normal)
        .expect("cannot start the netman thread");
}

/// The wired card as the network stack sees it.
fn wired() -> Wired {
    match crate::net::info() {
        Some((mac, cfg, _, _)) => {
            let mut w = Wired {
                present: true,
                mac,
                ..Wired::default()
            };
            if let Some(c) = cfg {
                w.ip = Some(c.ip.0.to_be_bytes());
                w.prefix = c.netmask.0.count_ones() as u8;
                w.gateway = c.gateway.0.to_be_bytes();
                w.dns = c.dns.0.to_be_bytes();
            }
            w
        }
        None => Wired::default(),
    }
}

/// The text of `/dev/netctl`.
pub fn status_text() -> String {
    let w = wired();
    MANAGER
        .lock()
        .as_ref()
        .map(|m| m.status_text(&w))
        .unwrap_or_default()
}

/// Runs `/dev/netctl` commands; false if one failed (the reason shows
/// in the `error` line).
pub fn command(text: &str) -> bool {
    let ok = MANAGER
        .lock()
        .as_mut()
        .is_some_and(|m| m.command(text).is_ok());
    // The saved networks are written by the thread: a device write runs
    // under the file system lock.
    WAKE.wake_all();
    ok
}

/// Writes the saved networks when they change.
extern "C" fn saver_thread(_: u64) -> u64 {
    loop {
        let text = MANAGER.lock().as_mut().and_then(|m| {
            m.dirty.then(|| {
                m.dirty = false;
                m.saved_file()
            })
        });
        if let Some(text) = text
            && let Err(e) = save(&text)
        {
            kwarn!("wifi: cannot save {}: {:?}", SAVED_FILE, e);
        }
        // A wake-up can come just before the wait: look again in 10 s.
        cpu::disable_interrupts();
        WAKE.wait(Some(crate::time::ticks() + 1000));
        cpu::enable_interrupts();
    }
}

fn save(text: &str) -> Result<(), velora_vfs::FsError> {
    let now = fs::now();
    fs::with(|v| {
        if v.resolve("/etc/velora", &Cred::ROOT).is_err() {
            v.create("/etc/velora", Kind::Dir, 0o755, &Cred::ROOT, now)?;
        }
        let node = match v.resolve(SAVED_FILE, &Cred::ROOT) {
            Ok(n) => n,
            Err(_) => v.create(SAVED_FILE, Kind::File, 0o600, &Cred::ROOT, now)?,
        };
        v.truncate(node, 0, now)?;
        v.write(node, 0, text.as_bytes(), now)?;
        Ok(())
    })
}
