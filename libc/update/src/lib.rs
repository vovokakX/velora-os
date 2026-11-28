//! `velora update` and `velora back` without I/O (D64): versions, the
//! GitHub Releases API, the signed manifest of an update, the boot menu with
//! two system slots and the order of writes that keeps the old system
//! bootable at every step. Tested on the host, including a power cut after
//! every disk write on a FAT32 ESP.
//!
//! An update is three files of a release: `velora` (the kernel),
//! `system.tar` (programs and shared files, mounted read-only at `/bin` and
//! `/usr`) and `velora-update.manifest` with its ed25519 signature
//! `velora-update.manifest.sig`. The manifest names the version and the
//! SHA-256 and size of the two files. Only the public key is in the
//! system ([`RELEASE_KEY`], `keys/velora-release.pub`); the private key is a
//! GitHub Actions secret.

#![cfg_attr(not(test), no_std)]

extern crate alloc;

pub mod bootconf;
pub mod install;
pub mod json;
pub mod manifest;
pub mod release;

use alloc::string::String;
use core::fmt;

/// The release signing key (ed25519, `keys/velora-release.pub`).
pub const RELEASE_KEY: [u8; 32] = hex32(include_str!("../../../keys/velora-release.pub"));

const fn hex_digit(c: u8) -> u8 {
    match c {
        b'0'..=b'9' => c - b'0',
        b'a'..=b'f' => c - b'a' + 10,
        b'A'..=b'F' => c - b'A' + 10,
        _ => panic!("not a hex digit"),
    }
}

/// 64 hex digits (surrounding white space allowed) at compile time.
const fn hex32(s: &str) -> [u8; 32] {
    let b = s.as_bytes();
    let mut start = 0;
    while start < b.len() && b[start].is_ascii_whitespace() {
        start += 1;
    }
    let mut out = [0u8; 32];
    let mut i = 0;
    while i < 32 {
        out[i] = hex_digit(b[start + 2 * i]) << 4 | hex_digit(b[start + 2 * i + 1]);
        i += 1;
    }
    let mut end = start + 64;
    while end < b.len() {
        assert!(b[end].is_ascii_whitespace(), "key is longer than 32 bytes");
        end += 1;
    }
    out
}

/// Lower-case hex of bytes.
pub fn hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push(char::from_digit((b >> 4) as u32, 16).unwrap());
        s.push(char::from_digit((b & 15) as u32, 16).unwrap());
    }
    s
}

/// Parses 64 hex digits.
pub fn unhex32(s: &str) -> Option<[u8; 32]> {
    let b = s.as_bytes();
    if b.len() != 64 {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, o) in out.iter_mut().enumerate() {
        let hi = (b[2 * i] as char).to_digit(16)?;
        let lo = (b[2 * i + 1] as char).to_digit(16)?;
        *o = (hi << 4 | lo) as u8;
    }
    Some(out)
}

/// A system version, `0.17.0` (a tag is `v0.17.0`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Version(pub u32, pub u32, pub u32);

impl Version {
    pub fn parse(s: &str) -> Option<Version> {
        let s = s.trim();
        let s = s.strip_prefix('v').unwrap_or(s);
        let mut it = s.splitn(3, '.');
        let mut num = || -> Option<u32> {
            let p = it.next()?;
            if p.is_empty() || p.len() > 9 || !p.bytes().all(|c| c.is_ascii_digit()) {
                return None;
            }
            p.parse().ok()
        };
        Some(Version(num()?, num()?, num()?))
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_and_the_key() {
        assert_eq!(Version::parse("v0.17.0"), Some(Version(0, 17, 0)));
        assert_eq!(Version::parse("1.2.3\n"), Some(Version(1, 2, 3)));
        assert!(Version::parse("v0.17").is_none());
        assert!(Version::parse("v0.17.0-rc1").is_none());
        assert!(Version(0, 17, 0) > Version(0, 16, 9));
        assert!(Version(1, 0, 0) > Version(0, 99, 99));
        assert_eq!(Version(0, 17, 0).to_string(), "0.17.0");
        assert_eq!(
            hex(&RELEASE_KEY),
            include_str!("../../../keys/velora-release.pub").trim()
        );
        assert_eq!(unhex32(&hex(&RELEASE_KEY)), Some(RELEASE_KEY));
        assert_eq!(unhex32("zz"), None);
    }
}
