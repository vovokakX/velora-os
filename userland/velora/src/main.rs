//! velora: system commands.
//!
//! - `velora update [--yes]`: checks the latest release on GitHub, shows
//!   its version and changes, asks, downloads, checks the signature and
//!   SHA-256, installs into the free slot.
//! - `velora update --check`: only shows the latest release (also in the
//!   Live system).
//! - `velora update --from DIR [--yes]`: the same from the files of a
//!   release in DIR (a USB drive, a machine without network).
//! - `velora back --list`: versions to go back to.
//! - `velora back VERSION [--yes]`: boots VERSION from the next start (kept
//!   on the disk, or downloaded like an update).
//!
//! How the slots work and why a power cut is safe: `velora_update`, D64.
//!
//! Signatures are checked with the release key built in. Root may trust
//! more keys (own builds, the QEMU test) in `/etc/velora/update-keys`: one
//! key in hex per line; the file must belong to root and be writable only
//! by root.

#![no_std]
#![no_main]

extern crate alloc;

mod https;

use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use velora_update::install::{self, Booted, Esp};
use velora_update::manifest::{self, Manifest};
use velora_update::release::{self, Release};
use velora_update::{RELEASE_KEY, Version, bootconf};
use vlibc::abi::errno;
use vlibc::fs::{self, File};
use vlibc::{env, eprintln, io, print, println, process};

vlibc::main!(main);

fn russian() -> bool {
    match fs::read("/etc/velora/locale.conf") {
        Ok(d) => String::from_utf8_lossy(&d)
            .lines()
            .find_map(|l| l.trim().strip_prefix("language="))
            .is_none_or(|l| l.trim().starts_with("ru")),
        Err(_) => true,
    }
}

/// Text in the system's language.
fn t<'a>(ru: &'a str, en: &'a str) -> &'a str {
    if russian() { ru } else { en }
}

fn usage() -> i32 {
    eprintln!("usage: velora update [--from DIR] [--yes]");
    eprintln!("       velora update --check");
    eprintln!("       velora back --list");
    eprintln!("       velora back VERSION [--yes]");
    2
}

fn main() -> i32 {
    let args = env::args();
    let rest: Vec<&str> = args.iter().skip(2).collect();
    let yes = rest.contains(&"--yes") || rest.contains(&"-y");
    let from = rest
        .iter()
        .position(|a| *a == "--from")
        .map(|i| rest.get(i + 1).copied());
    let words: Vec<&str> = rest
        .iter()
        .enumerate()
        .filter(|(i, a)| {
            !a.starts_with('-')
                && from.is_none_or(|_| rest.get(i.wrapping_sub(1)) != Some(&"--from"))
        })
        .map(|(_, a)| *a)
        .collect();
    let r = match (args.get(1), words.as_slice(), from) {
        (Some("update"), [], Some(Some(dir))) => update_from(dir, yes),
        (_, _, Some(None)) => return usage(),
        (Some("update"), [], None) if rest.contains(&"--check") => check(),
        (Some("update"), [], None) => update(yes),
        (Some("back"), [], None) if rest.contains(&"--list") => list(),
        (Some("back"), [v], None) => match Version::parse(v) {
            Some(v) => back(v, yes),
            None => Err(format!("{}: {}", t("не версия", "not a version"), v)),
        },
        _ => return usage(),
    };
    match r {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("velora: {}", e);
            1
        }
    }
}

/// The ESP as seen under its mount point (`/mnt/<disk>`).
struct MountedEsp {
    at: String,
}

fn ferr(path: &str, e: vlibc::Errno) -> String {
    format!("{}: error {}", path, e.0)
}

impl MountedEsp {
    fn p(&self, path: &str) -> String {
        format!("{}{}", self.at, path)
    }
}

impl Esp for MountedEsp {
    fn read(&mut self, path: &str) -> Result<Option<Vec<u8>>, String> {
        let p = self.p(path);
        match fs::read(&p) {
            Ok(d) => Ok(Some(d)),
            Err(e) if e.0 == errno::ENOENT => Ok(None),
            Err(e) => Err(ferr(&p, e)),
        }
    }
    fn mkdir(&mut self, path: &str) -> Result<(), String> {
        let p = self.p(path);
        match fs::mkdir(&p, 0o755) {
            Ok(()) => Ok(()),
            Err(e) if e.0 == errno::EEXIST => Ok(()),
            Err(e) => Err(ferr(&p, e)),
        }
    }
    fn create(&mut self, path: &str) -> Result<(), String> {
        let p = self.p(path);
        File::create(&p).map(|_| ()).map_err(|e| ferr(&p, e))
    }
    fn append(&mut self, path: &str, data: &[u8]) -> Result<(), String> {
        let p = self.p(path);
        let mut f = File::open_with(&p, fs::flags::WRITE | fs::flags::APPEND, 0)
            .map_err(|e| ferr(&p, e))?;
        f.write_all(data).map_err(|e| ferr(&p, e))
    }
    fn overwrite(&mut self, path: &str, data: &[u8]) -> Result<(), String> {
        let p = self.p(path);
        let mut f = File::open_with(&p, fs::flags::WRITE, 0).map_err(|e| ferr(&p, e))?;
        f.write_all(data).map_err(|e| ferr(&p, e))
    }
    fn remove(&mut self, path: &str) -> Result<(), String> {
        let p = self.p(path);
        match fs::remove(&p) {
            Ok(()) => Ok(()),
            Err(e) if e.0 == errno::ENOENT => Ok(()),
            Err(e) => Err(ferr(&p, e)),
        }
    }
    fn sync(&mut self) -> Result<(), String> {
        fs::sync().map_err(|e| ferr("sync", e))
    }
}

/// The running system and its ESP. Only root may change the boot menu.
fn system() -> Result<(Booted, MountedEsp), String> {
    let info = process::sysinfo().map_err(|e| ferr("sysinfo", e))?;
    let version = Version::parse(process::field_str(&info.version))
        .ok_or_else(|| "unknown system version".to_string())?;
    let cmdline = fs::read("/dev/cmdline")
        .map(|d| String::from_utf8_lossy(&d).trim().to_string())
        .unwrap_or_default();
    let booted = Booted::from_cmdline(&cmdline, version);
    let Some(root) = cmdline
        .split_whitespace()
        .find(|w| w.starts_with("velora.root="))
    else {
        return Err(t(
            "система не установлена на диск (Live-образ): обновлять нечего, скачайте новый образ",
            "the system is not installed (Live image): download the new image instead",
        )
        .to_string());
    };
    // The ESP is mounted at /mnt/<disk> at boot; it is the one whose menu
    // boots this root.
    let mut found = None;
    if let Ok(dir) = fs::read_dir("/mnt") {
        for e in dir.flatten() {
            let at = format!("/mnt/{}", e.name);
            if let Ok(d) = fs::read(&format!("{}{}", at, bootconf::PATH))
                && String::from_utf8_lossy(&d).contains(root)
            {
                found = Some(at);
                break;
            }
        }
    }
    let at = found.ok_or_else(|| {
        t(
            "не найден загрузочный раздел (ESP) этой системы в /mnt",
            "the boot partition (ESP) of this system is not mounted under /mnt",
        )
        .to_string()
    })?;
    if process::getuid().0 != 0 {
        return Err(t("нужны права root (войдите как root)", "run as root").to_string());
    }
    Ok((booted, MountedEsp { at }))
}

fn ask(question: &str) -> bool {
    print!("{} [y/N] ", question);
    let mut buf = [0u8; 64];
    let n = io::read_stdin(&mut buf).unwrap_or(0);
    let a = String::from_utf8_lossy(&buf[..n]).trim().to_lowercase();
    a == "y" || a == "yes" || a == "д" || a == "да"
}

fn api(path: &str) -> Result<Vec<u8>, String> {
    https::get(
        &format!("https://{}{}", release::API_HOST, path),
        "application/vnd.github+json",
        &mut |_| {},
    )
}

fn fetch_release(path: &str) -> Result<Release, String> {
    let body = api(path)?;
    release::parse(&String::from_utf8_lossy(&body))
        .ok_or_else(|| t("ответ GitHub не прочитан", "cannot read GitHub's answer").to_string())
}

/// Keys that may sign updates: the release key and root's own.
fn keys() -> Vec<[u8; 32]> {
    let mut keys = alloc::vec![RELEASE_KEY];
    let path = "/etc/velora/update-keys";
    let Ok(st) = fs::stat(path) else {
        return keys;
    };
    if st.uid != 0 || st.mode & 0o022 != 0 {
        eprintln!(
            "velora: {} {}",
            path,
            t(
                "пропущен: файл должен принадлежать root и быть доступен для записи только ему",
                "ignored: it must belong to root and be writable only by root"
            )
        );
        return keys;
    }
    if let Ok(d) = fs::read(path) {
        for l in String::from_utf8_lossy(&d).lines() {
            if let Some(k) = velora_update::unhex32(l.trim()) {
                keys.push(k);
            }
        }
    }
    keys
}

fn verify(text: &[u8], sig: &[u8]) -> Result<Manifest, String> {
    let mut last = manifest::Error::BadSignature;
    for k in keys() {
        match manifest::verify(text, sig, &k) {
            Ok(m) => return Ok(m),
            Err(e) => last = e,
        }
    }
    Err(match last {
        manifest::Error::BadSignature => t(
            "подпись обновления неверна: обновление не установлено",
            "the update's signature is wrong: nothing was installed",
        )
        .to_string(),
        manifest::Error::Format => {
            t("неизвестный формат обновления", "unknown update format").to_string()
        }
    })
}

/// Downloads one release file with a progress line.
fn download(rel: &Release, name: &str) -> Result<Vec<u8>, String> {
    let a = rel.asset(name).ok_or_else(|| {
        format!(
            "{}: {}",
            t("в релизе нет файла", "the release has no file"),
            name
        )
    })?;
    let total = a.size.max(1);
    let mut last = 0;
    let data = https::get(&a.url, "application/octet-stream", &mut |n| {
        let pct = (n as u64 * 100 / total).min(100);
        if pct >= last + 10 {
            last = pct;
            print!("\r  {} {}%", name, pct);
        }
    })?;
    println!("\r  {} {} KiB", name, data.len() / 1024);
    Ok(data)
}

/// A release from GitHub, checked and installed; the next boot starts it.
fn install(rel: &Release, booted: &Booted, esp: &mut MountedEsp) -> Result<(), String> {
    if !rel.has_update() {
        return Err(format!(
            "{} {}",
            rel.version,
            t(
                "выпущена без подписанного обновления: установите с образа",
                "has no signed update: install it from the image"
            )
        ));
    }
    println!("{}", t("Загрузка...", "Downloading..."));
    install_files(
        &mut |name| download(rel, name),
        Some(rel.version),
        booted,
        esp,
    )
    .map(|_| ())
}

/// Reads the signed manifest and the files through `get`, checks them and
/// installs them. Returns the version installed.
fn install_files(
    get: &mut dyn FnMut(&str) -> Result<Vec<u8>, String>,
    expect: Option<Version>,
    booted: &Booted,
    esp: &mut MountedEsp,
) -> Result<Version, String> {
    let text = get(manifest::MANIFEST)?;
    let sig = get(manifest::SIGNATURE)?;
    let m = verify(&text, &sig)?;
    if expect.is_some_and(|v| v != m.version) {
        return Err(t(
            "версия в подписанном описании не совпадает с релизом",
            "the signed manifest is for another version",
        )
        .to_string());
    }
    let mut files = Vec::new();
    for name in manifest::FILES {
        let want = m.file(name).unwrap();
        let data = get(name)?;
        if data.len() as u64 != want.size || velora_auth::sha256(&data) != want.sha256 {
            return Err(format!(
                "{}: {}",
                name,
                t(
                    "SHA-256 не совпадает с подписанным описанием: обновление не установлено",
                    "SHA-256 does not match the signed manifest: nothing was installed"
                )
            ));
        }
        files.push(data);
    }
    println!(
        "{}",
        t(
            "Подпись и SHA-256 верны. Установка...",
            "Signature and SHA-256 are correct. Installing..."
        )
    );
    let slot = install::begin(esp, booted)?;
    for (name, data) in manifest::FILES.iter().zip(&files) {
        install::create(esp, slot, name)?;
        for chunk in data.chunks(256 * 1024) {
            esp.append(&install::slot_file(slot, name), chunk)?;
        }
        install::check_file(esp, slot, m.file(name).unwrap())?;
    }
    install::finish(esp, booted, slot, &m)?;
    Ok(m.version)
}

fn update_from(dir: &str, yes: bool) -> Result<(), String> {
    let (booted, mut esp) = system()?;
    let mut get = |name: &str| -> Result<Vec<u8>, String> {
        let p = format!("{}/{}", dir, name);
        fs::read(&p).map_err(|e| ferr(&p, e))
    };
    // The version is known only from the signed manifest: check it first.
    let m = verify(&get(manifest::MANIFEST)?, &get(manifest::SIGNATURE)?)?;
    println!(
        "{} {} ({} {})",
        t(
            "Обновление из папки: версия",
            "Update from the folder: version"
        ),
        m.version,
        t("сейчас", "now"),
        booted.version
    );
    if !yes && !ask(t("Установить?", "Install?")) {
        return Ok(());
    }
    install_files(&mut get, Some(m.version), &booted, &mut esp)?;
    println!(
        "{}",
        t(
            "Обновление установлено. Рекомендуется перезагрузка.",
            "The update is installed. A restart is recommended."
        )
    );
    Ok(())
}

fn running_version() -> Result<Version, String> {
    let info = process::sysinfo().map_err(|e| ferr("sysinfo", e))?;
    Version::parse(process::field_str(&info.version))
        .ok_or_else(|| "unknown system version".to_string())
}

fn check() -> Result<(), String> {
    let now = running_version()?;
    println!("{}", t("Проверка обновлений...", "Checking for updates..."));
    let rel = fetch_release(&release::latest_path())?;
    println!(
        "{} {}, {} {}{}",
        t("Последний релиз:", "Latest release:"),
        rel.version,
        t("сейчас", "now"),
        now,
        if rel.version > now {
            t(" (есть обновление)", " (an update is available)")
        } else {
            ""
        }
    );
    Ok(())
}

fn update(yes: bool) -> Result<(), String> {
    let (booted, mut esp) = system()?;
    println!("{}", t("Проверка обновлений...", "Checking for updates..."));
    let rel = fetch_release(&release::latest_path())?;
    if rel.version <= booted.version {
        println!(
            "{} {}",
            t(
                "Установлена последняя версия:",
                "This is the latest version:"
            ),
            booted.version
        );
        return Ok(());
    }
    println!(
        "{} {} ({} {})\n",
        t("Доступна версия", "Version available:"),
        rel.version,
        t("сейчас", "now"),
        booted.version
    );
    println!("{}\n", rel.notes_text(russian()));
    if !yes && !ask(t("Установить?", "Install?")) {
        return Ok(());
    }
    install(&rel, &booted, &mut esp)?;
    println!(
        "{}",
        t(
            "Обновление установлено. Рекомендуется перезагрузка.",
            "The update is installed. A restart is recommended."
        )
    );
    Ok(())
}

fn list() -> Result<(), String> {
    let (booted, mut esp) = system()?;
    println!("{} {}", t("Сейчас:", "Now:"), booted.version);
    let kept = install::kept(&mut esp, &booted)?;
    for e in &kept {
        match e.version() {
            Some(v) => println!("  {}  {}", v, t("(на диске)", "(on the disk)")),
            None => println!("  {}  {}", e.title, t("(на диске)", "(on the disk)")),
        }
    }
    match api(&release::list_path()) {
        Ok(body) => {
            let list = release::parse_list(&String::from_utf8_lossy(&body)).unwrap_or_default();
            for r in list
                .iter()
                .filter(|r| r.has_update() && r.version != booted.version)
            {
                if kept.iter().all(|e| e.version() != Some(r.version)) {
                    println!("  {}  {}", r.version, t("(скачать)", "(download)"));
                }
            }
        }
        Err(e) => eprintln!(
            "velora: {}: {}",
            t("список релизов не получен", "no release list"),
            e
        ),
    }
    Ok(())
}

fn back(to: Version, yes: bool) -> Result<(), String> {
    let (booted, mut esp) = system()?;
    if to == booted.version {
        println!("{} {}", t("Уже работает версия", "Already running"), to);
        return Ok(());
    }
    println!(
        "{} {} -> {}.\n{}",
        t("Откат системы:", "Going back:"),
        booted.version,
        to,
        t(
            "Ядро и программы станут прежней версии. Ваши файлы и настройки не меняются, но настройки новых функций старая версия может не понимать.",
            "The kernel and programs go back to that version. Your files and settings stay, but the old version may not know settings of newer features."
        )
    );
    if !yes && !ask(t("Продолжить?", "Continue?")) {
        return Ok(());
    }
    let kept = install::kept(&mut esp, &booted)?;
    if let Some(e) = kept.iter().find(|e| e.version() == Some(to)) {
        install::switch_back(&mut esp, &booted, e)?;
    } else {
        let rel = fetch_release(&format!("/repos/{}/releases/tags/v{}", release::REPO, to))?;
        install(&rel, &booted, &mut esp)?;
    }
    println!(
        "{} {}. {}",
        t(
            "Со следующей загрузки работает версия",
            "From the next start the version is"
        ),
        to,
        t("Рекомендуется перезагрузка.", "A restart is recommended.")
    );
    Ok(())
}
