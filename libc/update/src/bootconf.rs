//! The boot menu (`/boot/limine.conf` on the ESP) of a system with update
//! slots: the default entry first, the previous system second.
//!
//! The file is always exactly [`SIZE`] bytes (one sector), padded with a
//! comment, and is changed only by writing it in place: a power cut leaves
//! either the old menu or the new one.

use crate::Version;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;

pub const SIZE: usize = 512;
pub const PATH: &str = "/boot/limine.conf";

/// Seconds the menu waits when there is a previous system to choose.
pub const MENU_TIMEOUT: u32 = 1;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub title: String,
    /// Path on the boot partition, `/boot/a/velora`.
    pub kernel: String,
    pub module: Option<String>,
    pub cmdline: String,
}

impl Entry {
    /// The entry of a slot (`a` or `b`).
    pub fn slot(slot: char, version: Version, base_cmdline: &str, previous: bool) -> Entry {
        let mut cmdline = base_cmdline.trim().to_string();
        if !cmdline.is_empty() {
            cmdline.push(' ');
        }
        cmdline += &format!("velora.slot={}", slot);
        Entry {
            title: title(version, previous),
            kernel: format!("/boot/{}/velora", slot),
            module: Some(format!("/boot/{}/system.tar", slot)),
            cmdline,
        }
    }

    pub fn slot_name(&self) -> Option<char> {
        let s = self.kernel.strip_prefix("/boot/")?;
        let (slot, rest) = s.split_once('/')?;
        (rest == "velora" && (slot == "a" || slot == "b")).then(|| slot.chars().next().unwrap())
    }

    /// The version in the title (`Velora OS 0.17.0`), if any.
    pub fn version(&self) -> Option<Version> {
        self.title.split_whitespace().find_map(Version::parse)
    }

    /// This entry as the default (`previous` false) or as the previous one.
    pub fn retitled(&self, previous: bool) -> Entry {
        let mut e = self.clone();
        e.title = match self.version() {
            Some(v) => title(v, previous),
            None if previous => "Velora OS (previous)".to_string(),
            None => "Velora OS".to_string(),
        };
        e
    }
}

fn title(v: Version, previous: bool) -> String {
    if previous {
        format!("Velora OS {} (previous)", v)
    } else {
        format!("Velora OS {}", v)
    }
}

/// The command line without the slot (`velora.root=...` and the rest).
pub fn base_cmdline(cmdline: &str) -> String {
    cmdline
        .split_whitespace()
        .filter(|w| !w.starts_with("velora.slot="))
        .collect::<Vec<_>>()
        .join(" ")
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BootConf {
    pub entries: Vec<Entry>,
}

impl BootConf {
    /// Reads the entries of a Limine configuration (other options are
    /// written anew by [`render`](Self::render)).
    pub fn parse(text: &str) -> Option<BootConf> {
        let mut entries: Vec<Entry> = Vec::new();
        for line in text.lines() {
            let t = line.trim();
            if t.starts_with('#') || t.is_empty() {
                continue;
            }
            if let Some(name) = t.strip_prefix('/') {
                entries.push(Entry {
                    title: name.trim().to_string(),
                    kernel: String::new(),
                    module: None,
                    cmdline: String::new(),
                });
                continue;
            }
            let Some(e) = entries.last_mut() else {
                continue;
            };
            let Some((k, v)) = t.split_once(':') else {
                continue;
            };
            let v = v.trim();
            match k.trim() {
                "path" | "kernel_path" => e.kernel = v.strip_prefix("boot():")?.to_string(),
                "module_path" => e.module = Some(v.strip_prefix("boot():")?.to_string()),
                "cmdline" | "kernel_cmdline" => e.cmdline = v.to_string(),
                _ => {}
            }
        }
        if entries.is_empty() || entries.iter().any(|e| e.kernel.is_empty()) {
            return None;
        }
        Some(BootConf { entries })
    }

    /// The file: exactly [`SIZE`] bytes, or `None` when the entries do not
    /// fit (a very long command line).
    pub fn render(&self) -> Option<Vec<u8>> {
        let timeout = if self.entries.len() > 1 {
            MENU_TIMEOUT
        } else {
            0
        };
        let mut s = format!(
            "# Velora OS (velora update)\ntimeout: {}\nserial: yes\nverbose: no\n",
            timeout
        );
        for e in &self.entries {
            s += &format!(
                "\n/{}\n    protocol: limine\n    path: boot():{}\n",
                e.title, e.kernel
            );
            if let Some(m) = &e.module {
                s += &format!("    module_path: boot():{}\n", m);
            }
            s += &format!("    cmdline: {}\n", e.cmdline);
        }
        pad(s.into_bytes())
    }
}

/// Pads text to [`SIZE`] bytes with a comment line.
pub fn pad(mut b: Vec<u8>) -> Option<Vec<u8>> {
    if !b.is_empty() && b.last() != Some(&b'\n') {
        b.push(b'\n');
    }
    if b.len() > SIZE {
        return None;
    }
    let left = SIZE - b.len();
    if left > 0 {
        b.extend(core::iter::repeat_n(b'#', left - 1));
        b.push(b'\n');
    }
    Some(b)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub const INSTALLED: &str = "# Velora OS (installed by velora-setup)\ntimeout: 0\nserial: yes\nverbose: no\n\n/Velora OS\n    protocol: limine\n    path: boot():/boot/velora\n    cmdline: velora.root=PARTUUID=0b5c4f6e-2a43-4b8e-9d3c-5e1f9a7b2c10\n";

    #[test]
    fn menus_are_read_and_written_in_one_sector() {
        let old = BootConf::parse(INSTALLED).unwrap();
        assert_eq!(old.entries.len(), 1);
        assert_eq!(old.entries[0].kernel, "/boot/velora");
        assert_eq!(old.entries[0].slot_name(), None);
        let base = base_cmdline(&old.entries[0].cmdline);
        let conf = BootConf {
            entries: alloc::vec![
                Entry::slot('b', Version(0, 17, 0), &base, false),
                old.entries[0].retitled(true),
            ],
        };
        let bytes = conf.render().unwrap();
        assert_eq!(bytes.len(), SIZE);
        let text = core::str::from_utf8(&bytes).unwrap();
        assert!(text.contains("timeout: 1\n"));
        let back = BootConf::parse(text).unwrap();
        assert_eq!(back.entries[0].slot_name(), Some('b'));
        assert_eq!(back.entries[0].version(), Some(Version(0, 17, 0)));
        assert_eq!(
            back.entries[0].module.as_deref(),
            Some("/boot/b/system.tar")
        );
        assert!(back.entries[0].cmdline.ends_with("velora.slot=b"));
        assert_eq!(back.entries[1].title, "Velora OS (previous)");
        assert_eq!(base_cmdline(&back.entries[0].cmdline), base);
        // Too long for one sector.
        let long = BootConf {
            entries: alloc::vec![Entry::slot('a', Version(1, 0, 0), &"x".repeat(600), false)],
        };
        assert_eq!(long.render(), None);
    }
}
