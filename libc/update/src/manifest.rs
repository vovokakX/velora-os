//! The signed manifest of an update:
//!
//! ```text
//! velora-update 1
//! version 0.17.0
//! file velora <sha256> <size>
//! file system.tar <sha256> <size>
//! ```
//!
//! `velora-update.manifest.sig` is the raw 64-byte ed25519 signature of
//! the manifest's bytes (`openssl pkeyutl -sign -rawin`).

use crate::{Version, hex, unhex32};
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use ed25519_dalek::{Signature, VerifyingKey};

/// Files of an update, in the order they are installed.
pub const FILES: [&str; 2] = ["velora", "system.tar"];

/// Release asset names.
pub const MANIFEST: &str = "velora-update.manifest";
pub const SIGNATURE: &str = "velora-update.manifest.sig";

/// Largest file accepted (the ESP holds both slots).
pub const MAX_FILE: u64 = 24 << 20;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileSum {
    pub name: String,
    pub sha256: [u8; 32],
    pub size: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Manifest {
    pub version: Version,
    pub files: Vec<FileSum>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// The signature does not match the key: the update is refused.
    BadSignature,
    /// Signed, but not a manifest this system understands.
    Format,
}

impl Manifest {
    pub fn file(&self, name: &str) -> Option<&FileSum> {
        self.files.iter().find(|f| f.name == name)
    }

    pub fn to_text(&self) -> String {
        let mut s = format!("velora-update 1\nversion {}\n", self.version);
        for f in &self.files {
            s += &format!("file {} {} {}\n", f.name, hex(&f.sha256), f.size);
        }
        s
    }

    /// Parses a manifest whose signature was checked.
    fn parse(text: &str) -> Result<Manifest, Error> {
        let mut lines = text.lines();
        if lines.next() != Some("velora-update 1") {
            return Err(Error::Format);
        }
        let mut version = None;
        let mut files: Vec<FileSum> = Vec::new();
        for l in lines {
            let w: Vec<&str> = l.split(' ').collect();
            match w.as_slice() {
                ["version", v] => version = Some(Version::parse(v).ok_or(Error::Format)?),
                ["file", name, sum, size] => {
                    let size: u64 = size.parse().map_err(|_| Error::Format)?;
                    if size > MAX_FILE || files.iter().any(|f| f.name == *name) {
                        return Err(Error::Format);
                    }
                    files.push(FileSum {
                        name: name.to_string(),
                        sha256: unhex32(sum).ok_or(Error::Format)?,
                        size,
                    });
                }
                [""] => {}
                _ => return Err(Error::Format),
            }
        }
        let m = Manifest {
            version: version.ok_or(Error::Format)?,
            files,
        };
        if FILES.iter().any(|n| m.file(n).is_none()) {
            return Err(Error::Format);
        }
        Ok(m)
    }
}

/// Checks the signature with `key`, then reads the manifest. Nothing in
/// an unsigned manifest is looked at.
pub fn verify(text: &[u8], sig: &[u8], key: &[u8; 32]) -> Result<Manifest, Error> {
    let key = VerifyingKey::from_bytes(key).map_err(|_| Error::BadSignature)?;
    let sig: [u8; 64] = sig.try_into().map_err(|_| Error::BadSignature)?;
    key.verify_strict(text, &Signature::from_bytes(&sig))
        .map_err(|_| Error::BadSignature)?;
    Manifest::parse(core::str::from_utf8(text).map_err(|_| Error::Format)?)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    /// A throwaway key for tests (not the release key).
    pub fn test_key() -> SigningKey {
        SigningKey::from_bytes(&[7; 32])
    }

    pub fn sample() -> Manifest {
        Manifest {
            version: Version(0, 17, 0),
            files: alloc::vec![
                FileSum {
                    name: "velora".into(),
                    sha256: [1; 32],
                    size: 10,
                },
                FileSum {
                    name: "system.tar".into(),
                    sha256: [2; 32],
                    size: 20,
                },
            ],
        }
    }

    #[test]
    fn only_signed_manifests_are_read() {
        let k = test_key();
        let pubkey = k.verifying_key().to_bytes();
        let text = sample().to_text();
        let sig = k.sign(text.as_bytes()).to_bytes();
        assert_eq!(verify(text.as_bytes(), &sig, &pubkey), Ok(sample()));
        // One changed byte, another key, a short signature.
        let bad = text.replace("0.17.0", "0.18.0");
        assert_eq!(
            verify(bad.as_bytes(), &sig, &pubkey),
            Err(Error::BadSignature)
        );
        assert_eq!(
            verify(text.as_bytes(), &sig, &crate::RELEASE_KEY),
            Err(Error::BadSignature)
        );
        assert_eq!(
            verify(text.as_bytes(), &sig[..63], &pubkey),
            Err(Error::BadSignature)
        );
        // Signed but missing a file.
        let partial = "velora-update 1\nversion 0.17.0\n";
        let sig = k.sign(partial.as_bytes()).to_bytes();
        assert_eq!(
            verify(partial.as_bytes(), &sig, &pubkey),
            Err(Error::Format)
        );
    }
}
