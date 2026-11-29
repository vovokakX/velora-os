//! Installing an update into the free slot and switching the boot menu,
//! in an order that keeps a bootable system after a power cut at any
//! point:
//!
//! 1. [`begin`]: the menu drops its entry for the target slot (one sector
//!    written in place), then the slot's old files are removed.
//! 2. The caller writes each file with [`create`]/[`Esp::append`], then
//!    [`check_file`] syncs, reads it back and compares SHA-256 and size
//!    with the signed manifest.
//! 3. [`finish`]: the menu gets the new slot first and the running system
//!    second (one sector again).
//!
//! The menu is never written while it names a file that is incomplete, and
//! the running system keeps its entry throughout. The user's files are on
//! the root partition and are not touched.

use crate::Version;
use crate::bootconf::{self, BootConf, Entry};
use crate::manifest::{FileSum, Manifest};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use velora_auth::sha256;

/// The EFI system partition, by paths from its root.
pub trait Esp {
    /// The whole file, `None` if there is none.
    fn read(&mut self, path: &str) -> Result<Option<Vec<u8>>, String>;
    /// Creates a directory if it is missing.
    fn mkdir(&mut self, path: &str) -> Result<(), String>;
    /// Creates an empty file (or empties one).
    fn create(&mut self, path: &str) -> Result<(), String>;
    fn append(&mut self, path: &str, data: &[u8]) -> Result<(), String>;
    /// Writes `data` at offset 0 without shortening the file.
    fn overwrite(&mut self, path: &str, data: &[u8]) -> Result<(), String>;
    /// Removes a file if it is there.
    fn remove(&mut self, path: &str) -> Result<(), String>;
    /// Makes everything written so far durable.
    fn sync(&mut self) -> Result<(), String>;
}

/// The system that runs now.
#[derive(Clone, Debug)]
pub struct Booted {
    /// `velora.slot=` of the kernel command line; `None` for a system
    /// installed before slots (kernel at `/boot/velora`).
    pub slot: Option<char>,
    pub version: Version,
    /// The kernel command line.
    pub cmdline: String,
}

impl Booted {
    pub fn from_cmdline(cmdline: &str, version: Version) -> Booted {
        let slot = cmdline
            .split_whitespace()
            .find_map(|w| w.strip_prefix("velora.slot="))
            .and_then(|s| match s {
                "a" => Some('a'),
                "b" => Some('b'),
                _ => None,
            });
        Booted {
            slot,
            version,
            cmdline: cmdline.trim().to_string(),
        }
    }

    /// The slot an update goes to.
    pub fn target(&self) -> char {
        if self.slot == Some('a') { 'b' } else { 'a' }
    }

    /// The menu entry of the running system.
    fn entry(&self, conf: &BootConf) -> Entry {
        let found = conf.entries.iter().find(|e| match self.slot {
            Some(s) => e.slot_name() == Some(s),
            None => e.slot_name().is_none(),
        });
        let mut e = match found {
            Some(e) => e.clone(),
            None => match self.slot {
                Some(s) => Entry::slot(
                    s,
                    self.version,
                    &bootconf::base_cmdline(&self.cmdline),
                    false,
                ),
                None => Entry {
                    title: String::new(),
                    kernel: "/boot/velora".to_string(),
                    module: None,
                    cmdline: self.cmdline.clone(),
                },
            },
        };
        // The running version is known for sure.
        e.title = format!("Velora OS {}", self.version);
        e
    }
}

pub fn slot_dir(slot: char) -> String {
    format!("/boot/{}", slot)
}

pub fn slot_file(slot: char, name: &str) -> String {
    format!("/boot/{}/{}", slot, name)
}

/// Reads the menu.
pub fn read_conf(esp: &mut dyn Esp) -> Result<BootConf, String> {
    let raw = esp
        .read(bootconf::PATH)?
        .ok_or_else(|| format!("{} not found", bootconf::PATH))?;
    let text = core::str::from_utf8(&raw).map_err(|_| "the boot menu is not text".to_string())?;
    BootConf::parse(text).ok_or_else(|| "the boot menu cannot be read".to_string())
}

/// Writes the menu in place. A menu shorter than one sector (written by
/// the installer) is first padded to a full sector: if the power fails
/// then, the file still holds the old menu.
pub fn write_conf(esp: &mut dyn Esp, conf: &BootConf) -> Result<(), String> {
    let new = conf.render().ok_or_else(|| {
        "the boot menu does not fit in 512 bytes (command line too long)".to_string()
    })?;
    let old = esp.read(bootconf::PATH)?.unwrap_or_default();
    if old.len() != bootconf::SIZE {
        let padded = bootconf::pad(old).ok_or_else(|| {
            "the boot menu is longer than 512 bytes; it was edited by hand".to_string()
        })?;
        esp.overwrite(bootconf::PATH, &padded)?;
        esp.sync()?;
    }
    esp.overwrite(bootconf::PATH, &new)?;
    esp.sync()
}

/// Step 1: frees the target slot. Returns it.
pub fn begin(esp: &mut dyn Esp, booted: &Booted) -> Result<char, String> {
    let conf = read_conf(esp)?;
    let target = booted.target();
    let me = booted.entry(&conf);
    if conf.entries.iter().any(|e| e.slot_name() == Some(target)) {
        // Keep only the running system while the slot is rewritten.
        write_conf(
            esp,
            &BootConf {
                entries: alloc::vec![me],
            },
        )?;
    }
    esp.mkdir("/boot")?;
    esp.mkdir(&slot_dir(target))?;
    for name in crate::manifest::FILES {
        esp.remove(&slot_file(target, name))?;
    }
    esp.sync()?;
    Ok(target)
}

/// Step 2: starts writing one file of the slot.
pub fn create(esp: &mut dyn Esp, slot: char, name: &str) -> Result<(), String> {
    esp.create(&slot_file(slot, name))
}

/// Step 2: after the last `append`, makes the file durable and checks what
/// is on the disk against the manifest.
pub fn check_file(esp: &mut dyn Esp, slot: char, want: &FileSum) -> Result<(), String> {
    esp.sync()?;
    let path = slot_file(slot, &want.name);
    let data = esp
        .read(&path)?
        .ok_or_else(|| format!("{} was not written", path))?;
    if data.len() as u64 != want.size {
        return Err(format!(
            "{}: {} bytes instead of {}",
            want.name,
            data.len(),
            want.size
        ));
    }
    if sha256(&data) != want.sha256 {
        return Err(format!(
            "{}: SHA-256 does not match the manifest",
            want.name
        ));
    }
    Ok(())
}

/// Step 3: boots the new slot from now on; the running system becomes the
/// previous entry.
pub fn finish(
    esp: &mut dyn Esp,
    booted: &Booted,
    slot: char,
    manifest: &Manifest,
) -> Result<(), String> {
    let conf = read_conf(esp)?;
    let me = booted.entry(&conf);
    let new = Entry::slot(
        slot,
        manifest.version,
        &bootconf::base_cmdline(&me.cmdline),
        false,
    );
    write_conf(
        esp,
        &BootConf {
            entries: alloc::vec![new, me.retitled(true)],
        },
    )
}

/// Versions kept on the disk that `velora back` can boot without a
/// download: the menu's entries other than the running system.
pub fn kept(esp: &mut dyn Esp, booted: &Booted) -> Result<Vec<Entry>, String> {
    let conf = read_conf(esp)?;
    let me = booted.entry(&conf);
    Ok(conf
        .entries
        .into_iter()
        .filter(|e| e.kernel != me.kernel)
        .collect())
}

/// `velora back` to a kept version: it becomes the default entry and the
/// running system the previous one (one sector).
pub fn switch_back(esp: &mut dyn Esp, booted: &Booted, to: &Entry) -> Result<(), String> {
    let conf = read_conf(esp)?;
    let me = booted.entry(&conf);
    for path in core::iter::once(&to.kernel).chain(to.module.iter()) {
        if esp.read(path)?.is_none() {
            return Err(format!("{} is missing", path));
        }
    }
    write_conf(
        esp,
        &BootConf {
            entries: alloc::vec![to.retitled(false), me.retitled(true)],
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bootconf::tests::INSTALLED;
    use crate::manifest::tests::test_key;
    use ed25519_dalek::Signer;
    use std::sync::{Arc, Mutex};
    use velora_fat::FatVolume;
    use velora_vfs::{BlockIo, Cred, Kind, MemDisk, Vfs};

    /// A disk shared between the file system and the test.
    #[derive(Clone)]
    struct Shared(Arc<Mutex<MemDisk>>);

    impl BlockIo for Shared {
        fn sector_size(&self) -> usize {
            self.0.lock().unwrap().sector_size()
        }
        fn sector_count(&self) -> u64 {
            self.0.lock().unwrap().sector_count()
        }
        fn read(&mut self, lba: u64, buf: &mut [u8]) -> velora_vfs::Result<()> {
            self.0.lock().unwrap().read(lba, buf)
        }
        fn write(&mut self, lba: u64, buf: &[u8]) -> velora_vfs::Result<()> {
            self.0.lock().unwrap().write(lba, buf)
        }
        fn flush(&mut self) -> velora_vfs::Result<()> {
            self.0.lock().unwrap().flush()
        }
    }

    struct VfsEsp(Vfs);

    const C: Cred = Cred::ROOT;

    fn e(x: velora_vfs::FsError) -> String {
        format!("{:?}", x)
    }

    impl Esp for VfsEsp {
        fn read(&mut self, path: &str) -> Result<Option<Vec<u8>>, String> {
            match self.0.read_all(path, &C) {
                Ok(d) => Ok(Some(d)),
                Err(velora_vfs::FsError::NotFound) => Ok(None),
                Err(x) => Err(e(x)),
            }
        }
        fn mkdir(&mut self, path: &str) -> Result<(), String> {
            match self.0.create(path, Kind::Dir, 0o755, &C, 0) {
                Ok(_) | Err(velora_vfs::FsError::Exists) => Ok(()),
                Err(x) => Err(e(x)),
            }
        }
        fn create(&mut self, path: &str) -> Result<(), String> {
            let n = match self.0.resolve(path, &C) {
                Ok(n) => n,
                Err(_) => self.0.create(path, Kind::File, 0o644, &C, 0).map_err(e)?,
            };
            self.0.truncate(n, 0, 0).map_err(e)
        }
        fn append(&mut self, path: &str, data: &[u8]) -> Result<(), String> {
            let n = self.0.resolve(path, &C).map_err(e)?;
            let at = self.0.stat(n).map_err(e)?.size;
            self.0.write(n, at, data, 0).map(|_| ()).map_err(e)
        }
        fn overwrite(&mut self, path: &str, data: &[u8]) -> Result<(), String> {
            let n = self.0.resolve(path, &C).map_err(e)?;
            self.0.write(n, 0, data, 0).map(|_| ()).map_err(e)
        }
        fn remove(&mut self, path: &str) -> Result<(), String> {
            match self.0.unlink(path, &C, 0) {
                Ok(()) | Err(velora_vfs::FsError::NotFound) => Ok(()),
                Err(x) => Err(e(x)),
            }
        }
        fn sync(&mut self) -> Result<(), String> {
            self.0.sync_all().map_err(e)
        }
    }

    fn mount(disk: Shared) -> VfsEsp {
        let fs = FatVolume::mount(disk, false).unwrap();
        let mut v = Vfs::new();
        v.mount("/", "esp", Box::new(fs)).unwrap();
        VfsEsp(v)
    }

    /// A 34 MiB FAT32 ESP with a system installed before slots.
    fn installed_esp() -> Vec<u8> {
        let mut d = MemDisk::new(512, 34 * 2048);
        velora_fat::format_fat32(&mut d, "ESP", 1).unwrap();
        let disk = Shared(Arc::new(Mutex::new(d)));
        let mut esp = mount(disk.clone());
        esp.mkdir("/boot").unwrap();
        for (p, data) in [
            ("/boot/velora", &b"old kernel"[..]),
            ("/boot/limine.conf", INSTALLED.as_bytes()),
        ] {
            esp.create(p).unwrap();
            esp.append(p, data).unwrap();
        }
        esp.sync().unwrap();
        drop(esp);
        Arc::try_unwrap(disk.0)
            .ok()
            .unwrap()
            .into_inner()
            .unwrap()
            .durable_image()
    }

    fn file(n: u8, len: usize) -> Vec<u8> {
        (0..len).map(|i| (i as u8).wrapping_mul(n) ^ n).collect()
    }

    fn manifest(version: Version, kernel: &[u8], system: &[u8]) -> Manifest {
        Manifest {
            version,
            files: alloc::vec![
                FileSum {
                    name: "velora".into(),
                    sha256: sha256(kernel),
                    size: kernel.len() as u64
                },
                FileSum {
                    name: "system.tar".into(),
                    sha256: sha256(system),
                    size: system.len() as u64
                },
            ],
        }
    }

    /// The whole update, as `velora update` does it.
    fn update(
        esp: &mut dyn Esp,
        booted: &Booted,
        m: &Manifest,
        kernel: &[u8],
        system: &[u8],
    ) -> Result<(), String> {
        let slot = begin(esp, booted)?;
        for (f, data) in m.files.iter().zip([kernel, system]) {
            create(esp, slot, &f.name)?;
            for chunk in data.chunks(3000) {
                esp.append(&slot_file(slot, &f.name), chunk)?;
            }
            check_file(esp, slot, f)?;
        }
        finish(esp, booted, slot, m)
    }

    /// Every entry of the menu names complete files: (kernel, module).
    fn bootable(image: Vec<u8>) -> Vec<(Vec<u8>, Option<Vec<u8>>)> {
        let mut esp = mount(Shared(Arc::new(Mutex::new(MemDisk::from_image(
            512, image,
        )))));
        let conf = read_conf(&mut esp).expect("the boot menu must stay readable");
        conf.entries
            .iter()
            .map(|e| {
                let k = esp.read(&e.kernel).unwrap().expect("kernel present");
                let m = e
                    .module
                    .as_ref()
                    .map(|m| esp.read(m).unwrap().expect("module present"));
                (k, m)
            })
            .collect()
    }

    #[test]
    fn updates_survive_a_power_cut_after_any_write() {
        let k1 = file(3, 9_000);
        let s1 = file(5, 21_000);
        let m1 = manifest(Version(0, 17, 0), &k1, &s1);
        let legacy = Booted::from_cmdline(
            "velora.root=PARTUUID=0b5c4f6e-2a43-4b8e-9d3c-5e1f9a7b2c10",
            Version(0, 16, 0),
        );
        // The writes of a whole update, then a cut after each of them.
        let disk = Shared(Arc::new(Mutex::new(MemDisk::from_image(
            512,
            installed_esp(),
        ))));
        disk.0.lock().unwrap().set_write_cache(true);
        let mut esp = mount(disk.clone());
        update(&mut esp, &legacy, &m1, &k1, &s1).unwrap();
        let total = disk.0.lock().unwrap().writes;
        let after = bootable(disk.0.lock().unwrap().durable_image());
        assert_eq!(after.len(), 2);
        assert_eq!(after[0], (k1.clone(), Some(s1.clone())));
        assert_eq!(after[1], (b"old kernel".to_vec(), None));
        let mut saw_old = false;
        let mut saw_new = false;
        for n in 0..total {
            let mut d = MemDisk::from_image(512, installed_esp());
            d.set_write_cache(true);
            d.cut_power_after(n);
            let disk = Shared(Arc::new(Mutex::new(d)));
            let mut esp = mount(disk.clone());
            let _ = update(&mut esp, &legacy, &m1, &k1, &s1);
            let image = disk.0.lock().unwrap().durable_image();
            let entries = bootable(image);
            match entries[0].1 {
                None => saw_old = true,
                Some(_) => {
                    assert_eq!(entries[0], (k1.clone(), Some(s1.clone())));
                    saw_new = true;
                }
            }
        }
        assert!(saw_old && saw_new);

        // A second update from slot a goes to slot b; then back to 0.17.0.
        let mut esp = mount(Shared(Arc::new(Mutex::new(MemDisk::from_image(
            512,
            disk.0.lock().unwrap().durable_image(),
        )))));
        let in_a = Booted::from_cmdline(
            &read_conf(&mut esp).unwrap().entries[0].cmdline,
            Version(0, 17, 0),
        );
        assert_eq!(in_a.slot, Some('a'));
        let k2 = file(7, 30_000);
        let s2 = file(9, 50_000);
        let m2 = manifest(Version(0, 18, 0), &k2, &s2);
        // A file that does not match the manifest stops the update; the
        // menu still boots slot a.
        let slot = begin(&mut esp, &in_a).unwrap();
        create(&mut esp, slot, "velora").unwrap();
        esp.append("/boot/b/velora", b"tampered").unwrap();
        assert!(
            check_file(&mut esp, slot, &m2.files[0])
                .unwrap_err()
                .contains("bytes")
        );
        let conf = read_conf(&mut esp).unwrap();
        assert_eq!(conf.entries.len(), 2);
        assert_eq!(conf.entries[0].slot_name(), Some('a'));
        update(&mut esp, &in_a, &m2, &k2, &s2).unwrap();
        let conf = read_conf(&mut esp).unwrap();
        assert_eq!(conf.entries[0].slot_name(), Some('b'));
        assert_eq!(conf.entries[1].title, "Velora OS 0.17.0 (previous)");
        let in_b = Booted::from_cmdline(&conf.entries[0].cmdline, Version(0, 18, 0));
        let kept = kept(&mut esp, &in_b).unwrap();
        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].version(), Some(Version(0, 17, 0)));
        switch_back(&mut esp, &in_b, &kept[0]).unwrap();
        let conf = read_conf(&mut esp).unwrap();
        assert_eq!(conf.entries[0].title, "Velora OS 0.17.0");
        assert_eq!(conf.entries[0].slot_name(), Some('a'));
        assert_eq!(conf.entries[1].title, "Velora OS 0.18.0 (previous)");
        // The manifest of a real update is signed; a test key here.
        let sig = test_key().sign(m2.to_text().as_bytes()).to_bytes();
        let pubkey = test_key().verifying_key().to_bytes();
        assert_eq!(
            crate::manifest::verify(m2.to_text().as_bytes(), &sig, &pubkey),
            Ok(m2)
        );
    }
}
