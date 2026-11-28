//! Intel Wi-Fi cards (the `iwlwifi` family) without the hardware:
//! which cards there are, which firmware file each needs, and reading the
//! firmware file (the TLV format). No_std + alloc, tested on the host.
//!
//! The kernel driver finds a card by its PCI id, resets it and checks its
//! firmware. Uploading the firmware, the 802.11 commands and WPA2 are NOT
//! IMPLEMENTED (D63): the cards cannot be tried in QEMU, and none of this
//! was tried on hardware.

#![cfg_attr(not(test), no_std)]

extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;

/// A family of cards and its firmware file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Family {
    pub name: &'static str,
    /// File in `/lib/firmware/intel/iwlwifi/`.
    pub firmware: &'static str,
}

pub const AC_7265: Family = Family {
    name: "Intel Wireless-AC 7265",
    firmware: "iwlwifi-7265D-29.ucode",
};
pub const AC_8265: Family = Family {
    name: "Intel Wireless-AC 8265",
    firmware: "iwlwifi-8265-36.ucode",
};
pub const AC_9260: Family = Family {
    name: "Intel Wireless-AC 9260",
    firmware: "iwlwifi-9260-th-b0-jf-b0-46.ucode",
};
pub const AC_9560: Family = Family {
    name: "Intel Wireless-AC 9560",
    firmware: "iwlwifi-9000-pu-b0-jf-b0-46.ucode",
};
pub const AX_200: Family = Family {
    name: "Intel Wi-Fi 6 AX200",
    firmware: "iwlwifi-cc-a0-77.ucode",
};
pub const AX_201: Family = Family {
    name: "Intel Wi-Fi 6 AX201",
    firmware: "iwlwifi-QuZ-a0-hr-b0-77.ucode",
};
pub const AX_210: Family = Family {
    name: "Intel Wi-Fi 6E AX210",
    firmware: "iwlwifi-ty-a0-gf-a0-89.ucode",
};

/// PCI device ids (vendor 8086) and their family. Cards built into the
/// chipset (CNVi: 9560, AX201, AX211) have the id of the chipset part.
pub const DEVICES: &[(u16, Family)] = &[
    (0x095a, AC_7265),
    (0x095b, AC_7265),
    (0x24fd, AC_8265),
    (0x2526, AC_9260),
    (0x9df0, AC_9560),
    (0xa370, AC_9560),
    (0x31dc, AC_9560),
    (0x30dc, AC_9560),
    (0x2723, AX_200),
    (0x02f0, AX_201),
    (0x06f0, AX_201),
    (0x34f0, AX_201),
    (0x43f0, AX_201),
    (0xa0f0, AX_201),
    (0x2725, AX_210),
];

pub fn family(device: u16) -> Option<Family> {
    DEVICES.iter().find(|d| d.0 == device).map(|d| d.1)
}

/// What a firmware file holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Firmware {
    /// The text in the header, such as `release/core43::6f9f215c`.
    pub human: String,
    pub version: (u32, u32),
    /// Sections of code and data to upload: (type, length).
    pub sections: Vec<(u32, usize)>,
    /// All records: (type, length).
    pub records: usize,
}

/// TLV record types that carry sections of the runtime and init images.
const SEC_RT: u32 = 19;
const SEC_INIT: u32 = 20;
const SEC_WOWLAN: u32 = 21;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FwError {
    /// Not the TLV format (no `IWL\n` magic).
    Magic,
    /// A record runs past the end of the file.
    Truncated,
    /// No code sections.
    Empty,
}

fn u32_at(d: &[u8], at: usize) -> Option<u32> {
    d.get(at..at + 4)
        .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

/// Reads a firmware file: a zero word, `IWL\n`, 64 bytes of text, the
/// version and build, 8 bytes, then records of (type, length, data padded
/// to 4 bytes).
pub fn parse(d: &[u8]) -> Result<Firmware, FwError> {
    if d.len() < 88 || u32_at(d, 0) != Some(0) || &d[4..8] != b"IWL\n" {
        return Err(FwError::Magic);
    }
    let human: String = d[8..72]
        .iter()
        .take_while(|&&b| b != 0)
        .map(|&b| b as char)
        .collect();
    let version = (u32_at(d, 72).unwrap(), u32_at(d, 76).unwrap());
    let mut at = 88;
    let mut sections = Vec::new();
    let mut records = 0;
    while at + 8 <= d.len() {
        let ty = u32_at(d, at).unwrap();
        let len = u32_at(d, at + 4).unwrap() as usize;
        let end = at + 8 + len;
        if end > d.len() {
            return Err(FwError::Truncated);
        }
        if matches!(ty, SEC_RT | SEC_INIT | SEC_WOWLAN) {
            sections.push((ty, len));
        }
        records += 1;
        at = (end + 3) & !3;
    }
    if sections.is_empty() {
        return Err(FwError::Empty);
    }
    Ok(Firmware {
        human,
        version,
        sections,
        records,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(out: &mut Vec<u8>, ty: u32, data: &[u8]) {
        out.extend_from_slice(&ty.to_le_bytes());
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(data);
        while !out.len().is_multiple_of(4) {
            out.push(0);
        }
    }

    #[test]
    fn firmware_files_are_read_and_cards_known() {
        let mut f = vec![0, 0, 0, 0];
        f.extend_from_slice(b"IWL\n");
        let mut text = [0u8; 64];
        text[..13].copy_from_slice(b"release/test1");
        f.extend_from_slice(&text);
        f.extend_from_slice(&46u32.to_le_bytes());
        f.extend_from_slice(&7u32.to_le_bytes());
        f.extend_from_slice(&[0; 8]);
        record(&mut f, 1, b"abc");
        record(&mut f, SEC_RT, &[1, 2, 3, 4, 5, 6]);
        record(&mut f, SEC_INIT, &[9; 12]);
        let fw = parse(&f).unwrap();
        assert_eq!(fw.human, "release/test1");
        assert_eq!(fw.version, (46, 7));
        assert_eq!(fw.sections, vec![(SEC_RT, 6), (SEC_INIT, 12)]);
        assert_eq!(fw.records, 3);
        // Cut in the middle of a record; not a firmware file.
        assert_eq!(parse(&f[..f.len() - 4]), Err(FwError::Truncated));
        assert_eq!(parse(b"not firmware at all"), Err(FwError::Magic));
        assert_eq!(family(0x2723), Some(AX_200));
        assert_eq!(family(0x1234), None);
    }

    /// A real file from linux-firmware, if one is given in
    /// `VELORA_IWL_FW` (it is not in the repository).
    #[test]
    fn a_real_firmware_file() {
        let Ok(path) = std::env::var("VELORA_IWL_FW") else {
            return;
        };
        let d = std::fs::read(path).unwrap();
        let fw = parse(&d).unwrap();
        assert!(fw.sections.len() > 4, "{:?}", fw);
    }
}
