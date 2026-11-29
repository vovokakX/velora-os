//! Intel Wi-Fi cards (`velora_iwlwifi`): found by PCI id, woken and
//! reset, their firmware file looked for in `/lib/firmware`.
//!
//! NOT IMPLEMENTED (D63): uploading the firmware, the 802.11 commands
//! (scan, association) and WPA2. The card is shown to the network
//! manager, which reports that the driver cannot scan yet. None of this
//! was tried on hardware: QEMU has no Wi-Fi cards.

use super::pci;
use crate::mm::mmio;
use crate::time;
use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use velora_iwlwifi::{Family, family};
use velora_netman::{Failure, Network, Radio};

const CSR_HW_IF_CONFIG: u64 = 0x000;
const CSR_RESET: u64 = 0x020;
const CSR_GP_CNTRL: u64 = 0x024;
const CSR_HW_REV: u64 = 0x028;

const RESET_SW: u32 = 1 << 7;
const GP_INIT_DONE: u32 = 1 << 2;
const GP_MAC_CLOCK_READY: u32 = 1 << 0;

/// Where firmware files are looked for.
pub const FIRMWARE_DIR: &str = "/lib/firmware/intel/iwlwifi";

pub struct IntelRadio {
    name: String,
}

impl Radio for IntelRadio {
    fn name(&self) -> &str {
        &self.name
    }

    fn scan(&mut self) -> Result<Vec<Network>, Failure> {
        // NOT IMPLEMENTED: the firmware is not uploaded, so the card
        // cannot scan.
        Err(Failure::Unsupported)
    }

    fn connect(&mut self, _net: &Network, _password: &str) -> Result<(), Failure> {
        Err(Failure::Unsupported)
    }

    fn disconnect(&mut self) {}
}

/// Finds the first Intel Wi-Fi card, resets it and checks its firmware.
pub fn probe() -> Option<Box<dyn Radio>> {
    let devs = pci::devices();
    let (d, fam) = devs
        .iter()
        .filter(|d| d.vendor == 0x8086)
        .find_map(|d| family(d.device).map(|f| (d, f)))?;
    match start(d, fam) {
        Ok(rev) => {
            let fw = firmware_note(fam);
            crate::kok!("wifi: {} (rev {:#x}), {}", fam.name, rev, fw);
        }
        Err(e) => crate::kwarn!("wifi: {} at {}: {}", fam.name, d.addr, e),
    }
    Some(Box::new(IntelRadio {
        name: String::from(fam.name),
    }))
}

/// Wakes the card's MAC and resets it; returns the hardware revision.
fn start(d: &velora_pci::Device, _fam: Family) -> Result<u32, &'static str> {
    velora_pci::enable_device(pci::config(), d.addr);
    let (bar, size) = d.bars[0].memory().ok_or("BAR0 missing")?;
    let regs = mmio::map(bar, size.max(0x2000)).ok_or("cannot map registers")?;
    // SAFETY: registers of the mapped BAR0.
    let r = |o: u64| unsafe { mmio::read32(regs + o) };
    // SAFETY: as above.
    let w = |o: u64, v: u32| unsafe { mmio::write32(regs + o, v) };
    let rev = r(CSR_HW_REV);
    if rev == u32::MAX {
        return Err("does not answer");
    }
    w(CSR_RESET, RESET_SW);
    time::delay_us(5000);
    w(CSR_GP_CNTRL, r(CSR_GP_CNTRL) | GP_INIT_DONE);
    for _ in 0..250 {
        if r(CSR_GP_CNTRL) & GP_MAC_CLOCK_READY != 0 {
            let _ = r(CSR_HW_IF_CONFIG);
            return Ok(rev);
        }
        time::delay_us(100);
    }
    Err("the MAC clock does not start")
}

/// What the firmware file of `fam` looks like, for the boot log.
fn firmware_note(fam: Family) -> String {
    let path = format!("{}/{}", FIRMWARE_DIR, fam.firmware);
    match crate::fs::with(|v| v.read_all(&path, &velora_vfs::Cred::ROOT)) {
        Ok(data) => match velora_iwlwifi::parse(&data) {
            Ok(fw) => format!(
                "firmware {} ({} sections); NOT IMPLEMENTED: upload, scanning, WPA2",
                fw.human,
                fw.sections.len()
            ),
            Err(e) => format!("firmware {} is not valid: {:?}", path, e),
        },
        Err(_) => format!("no firmware ({} missing)", path),
    }
}
