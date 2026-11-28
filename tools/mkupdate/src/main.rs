//! mkupdate: the files of a signed system update (D64).
//!
//! ```text
//! mkupdate --key KEY.pem --version 0.17.0 --kernel KERNEL --system SYSTEM.tar --out DIR
//!          [--expect-public HEX]
//! mkupdate --public KEY.pem
//! mkupdate --new-test-key KEY.pem
//! ```
//!
//! KEY.pem is an ed25519 private key in PKCS#8 PEM (`openssl genpkey
//! -algorithm ed25519`). The release workflow takes it from the GitHub
//! secret `VELORA_SIGNING_KEY` and passes `--expect-public` with
//! `keys/velora-release.pub`, so a wrong secret fails the release instead
//! of publishing updates no system accepts. `--new-test-key` makes a
//! throwaway key for tests; it is never the release key.

use ed25519_dalek::{Signer, SigningKey};
use std::path::Path;
use std::process::exit;
use velora_update::manifest::{self, FileSum, Manifest};
use velora_update::{Version, hex, unhex32};

/// DER of an ed25519 PKCS#8 private key before its 32-byte seed.
const PKCS8_PREFIX: [u8; 16] = [
    0x30, 0x2e, 0x02, 0x01, 0x00, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x70, 0x04, 0x22, 0x04, 0x20,
];

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn unbase64(s: &str) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut acc = 0u32;
    let mut bits = 0;
    for c in s.bytes().filter(|c| !c.is_ascii_whitespace() && *c != b'=') {
        let v = B64.iter().position(|&b| b == c)? as u32;
        acc = acc << 6 | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    Some(out)
}

fn base64(d: &[u8]) -> String {
    let mut s = String::new();
    for c in d.chunks(3) {
        let n = c.len();
        let v = (c[0] as u32) << 16
            | (*c.get(1).unwrap_or(&0) as u32) << 8
            | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            if i <= n {
                s.push(B64[(v >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                s.push('=');
            }
        }
    }
    s
}

fn read_key(path: &str) -> Result<SigningKey, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {}", path, e))?;
    let body: String = text.lines().filter(|l| !l.starts_with("-----")).collect();
    let der = unbase64(&body).ok_or("the key is not PEM")?;
    if der.len() != 48 || der[..16] != PKCS8_PREFIX {
        return Err("not an ed25519 private key in PKCS#8".into());
    }
    let seed: [u8; 32] = der[16..].try_into().unwrap();
    Ok(SigningKey::from_bytes(&seed))
}

fn write_key(path: &str) -> Result<(), String> {
    let mut seed = [0u8; 32];
    getrandom(&mut seed)?;
    let mut der = PKCS8_PREFIX.to_vec();
    der.extend_from_slice(&seed);
    let pem = format!(
        "-----BEGIN PRIVATE KEY-----\n{}\n-----END PRIVATE KEY-----\n",
        base64(&der)
    );
    std::fs::write(path, pem).map_err(|e| format!("{}: {}", path, e))
}

/// Random bytes for a test key: std has no public API for the system's
/// random numbers, but the keys of `RandomState` come from it (128 bits per
/// thread). Good enough for a throwaway test key, not for a release key
/// (that one comes from `openssl genpkey`).
fn getrandom(buf: &mut [u8]) -> Result<(), String> {
    use std::hash::{BuildHasher, Hasher};
    for chunk in buf.chunks_mut(8) {
        let mut h = std::collections::hash_map::RandomState::new().build_hasher();
        h.write_usize(chunk.as_ptr() as usize);
        let v = h.finish().to_le_bytes();
        chunk.copy_from_slice(&v[..chunk.len()]);
    }
    Ok(())
}

fn arg(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1).cloned())
}

fn run(args: &[String]) -> Result<(), String> {
    if let Some(p) = arg(args, "--new-test-key") {
        return write_key(&p);
    }
    if let Some(p) = arg(args, "--public") {
        println!("{}", hex(&read_key(&p)?.verifying_key().to_bytes()));
        return Ok(());
    }
    let need = |n: &str| arg(args, n).ok_or_else(|| format!("missing {}", n));
    let key = read_key(&need("--key")?)?;
    if let Some(want) = arg(args, "--expect-public") {
        let want = unhex32(want.trim()).ok_or("--expect-public: not 64 hex digits")?;
        if key.verifying_key().to_bytes() != want {
            return Err(
                "the signing key does not match the public key built into the system".into(),
            );
        }
    }
    let version = Version::parse(&need("--version")?).ok_or("--version: not a version")?;
    let out = need("--out")?;
    std::fs::create_dir_all(&out).map_err(|e| format!("{}: {}", out, e))?;
    let mut files = Vec::new();
    let mut sums = String::new();
    for (name, src) in [
        ("velora", need("--kernel")?),
        ("system.tar", need("--system")?),
    ] {
        let data = std::fs::read(&src).map_err(|e| format!("{}: {}", src, e))?;
        if data.len() as u64 > manifest::MAX_FILE {
            return Err(format!("{}: larger than {} bytes", src, manifest::MAX_FILE));
        }
        let sum = velora_auth::sha256(&data);
        sums += &format!("{}  {}\n", hex(&sum), name);
        std::fs::write(Path::new(&out).join(name), &data).map_err(|e| e.to_string())?;
        files.push(FileSum {
            name: name.into(),
            sha256: sum,
            size: data.len() as u64,
        });
    }
    let m = Manifest { version, files };
    let text = m.to_text();
    let sig = key.sign(text.as_bytes()).to_bytes();
    // Check what systems will check.
    let public = key.verifying_key().to_bytes();
    if manifest::verify(text.as_bytes(), &sig, &public) != Ok(m) {
        return Err("the signature does not verify".into());
    }
    let w =
        |n: &str, d: &[u8]| std::fs::write(Path::new(&out).join(n), d).map_err(|e| e.to_string());
    w(manifest::MANIFEST, text.as_bytes())?;
    w(manifest::SIGNATURE, &sig)?;
    w("velora-update.sha256", sums.as_bytes())?;
    println!("mkupdate: {} signed by {}", version, hex(&public));
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Err(e) = run(&args) {
        eprintln!("mkupdate: {}", e);
        exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_round_trip_through_pem() {
        let dir = std::env::temp_dir().join(format!("mkupdate-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("k.pem").to_string_lossy().into_owned();
        write_key(&p).unwrap();
        let a = read_key(&p).unwrap();
        // An openssl-made key: the same layout.
        let der = unbase64(&base64(&[&PKCS8_PREFIX[..], &[9; 32]].concat())).unwrap();
        assert_eq!(&der[16..], &[9; 32]);
        assert_ne!(a.to_bytes(), [0; 32]);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
