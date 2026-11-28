//! /dev: null, zero, console, kmsg (the kernel log), mouse (4-byte
//! packets: buttons, dx, dy, wheel; relative movements only; reads do not
//! wait), pointer (8-byte packets of every mouse and tablet event,
//! `velora_abi::pointer`; reads do not wait), keyboard (8-byte key
//! packets, `velora_abi::key`; reads do not wait), audio (48 kHz 16-bit
//! stereo samples; a write takes what fits in the buffer, `Busy` when
//! nothing does), mixer (volume, mute and output as text,
//! `velora_hda::mixer`), netctl (the network manager as text,
//! `velora_netman`), cmdline (the kernel command line, read-only; `velora`
//! finds its update slot there, D64) and one node per disk.
//!
//! Disks are read and written at byte offsets that are multiples of the
//! sector size. The console node is turned into a console handle when it
//! is opened; reading it through the VFS is refused.

use crate::drivers::block::{self, BlockDevice};
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;
use velora_vfs::{DirEntry, FileSystem, FsError, Ino, Kind, NewAttr, Result, Stat};

const ROOT: Ino = 1;
const NULL: Ino = 2;
const ZERO: Ino = 3;
pub const CONSOLE_INO: Ino = 4;
const KMSG: Ino = 5;
const MOUSE: Ino = 6;
const KEYBOARD: Ino = 7;
const POINTER: Ino = 8;
const AUDIO: Ino = 9;
const MIXER: Ino = 10;
const NETCTL: Ino = 11;
const CMDLINE: Ino = 12;
const FIRST_DISK: Ino = 16;

pub struct DevFs {
    disks: Vec<Arc<dyn BlockDevice>>,
}

impl DevFs {
    /// Takes the disks known now (drivers start before the VFS).
    pub fn new() -> Self {
        Self {
            disks: block::devices(),
        }
    }

    fn names(&self) -> Vec<(String, Ino, Kind)> {
        let mut v = alloc::vec![
            (String::from("null"), NULL, Kind::CharDevice),
            (String::from("zero"), ZERO, Kind::CharDevice),
            (String::from("console"), CONSOLE_INO, Kind::CharDevice),
            (String::from("kmsg"), KMSG, Kind::File),
            (String::from("mouse"), MOUSE, Kind::CharDevice),
            (String::from("keyboard"), KEYBOARD, Kind::CharDevice),
            (String::from("pointer"), POINTER, Kind::CharDevice),
            (String::from("audio"), AUDIO, Kind::CharDevice),
            (String::from("mixer"), MIXER, Kind::File),
            (String::from("netctl"), NETCTL, Kind::File),
            (String::from("cmdline"), CMDLINE, Kind::File),
        ];
        for (i, d) in self.disks.iter().enumerate() {
            v.push((
                String::from(d.name()),
                FIRST_DISK + i as Ino,
                Kind::BlockDevice,
            ));
        }
        v
    }

    fn disk(&self, ino: Ino) -> Option<&Arc<dyn BlockDevice>> {
        ino.checked_sub(FIRST_DISK)
            .and_then(|i| self.disks.get(i as usize))
    }

    /// Checks a disk transfer; returns the starting sector and the length
    /// cut to the end of the disk.
    fn disk_range(d: &dyn BlockDevice, offset: u64, len: usize) -> Result<(u64, usize)> {
        let ss = d.sector_size() as u64;
        if !offset.is_multiple_of(ss) || !(len as u64).is_multiple_of(ss) {
            return Err(FsError::Invalid);
        }
        let size = d.size_bytes();
        if offset >= size {
            return Ok((0, 0));
        }
        Ok((offset / ss, (len as u64).min(size - offset) as usize))
    }
}

impl FileSystem for DevFs {
    fn fs_type(&self) -> &'static str {
        "devfs"
    }

    fn root(&self) -> Ino {
        ROOT
    }

    fn read_only(&self) -> bool {
        false
    }

    fn stat(&mut self, ino: Ino) -> Result<Stat> {
        let (kind, mode, size) = match ino {
            ROOT => (Kind::Dir, 0o755, 0),
            NULL | ZERO | CONSOLE_INO => (Kind::CharDevice, 0o666, 0),
            KMSG => (Kind::File, 0o444, crate::console::klog::len() as u64),
            MOUSE | KEYBOARD | POINTER => (Kind::CharDevice, 0o444, 0),
            AUDIO => (Kind::CharDevice, 0o666, 0),
            MIXER | NETCTL => (Kind::File, 0o666, 0),
            CMDLINE => (Kind::File, 0o444, 0),
            _ => {
                let d = self.disk(ino).ok_or(FsError::NotFound)?;
                (Kind::BlockDevice, 0o600, d.size_bytes())
            }
        };
        Ok(Stat {
            ino,
            kind,
            mode,
            uid: 0,
            gid: 0,
            nlink: 1,
            size,
            allocated: 0,
            mtime: 0,
            ctime: 0,
        })
    }

    fn lookup(&mut self, dir: Ino, name: &str) -> Result<Ino> {
        if dir != ROOT {
            return Err(FsError::NotDir);
        }
        self.names()
            .into_iter()
            .find(|(n, ..)| n == name)
            .map(|(_, ino, _)| ino)
            .ok_or(FsError::NotFound)
    }

    fn readdir(&mut self, dir: Ino, pos: u64) -> Result<Option<(DirEntry, u64)>> {
        if dir != ROOT {
            return Err(FsError::NotDir);
        }
        Ok(self
            .names()
            .into_iter()
            .nth(pos as usize)
            .map(|(name, ino, kind)| (DirEntry { ino, kind, name }, pos + 1)))
    }

    fn read(&mut self, ino: Ino, offset: u64, buf: &mut [u8]) -> Result<usize> {
        match ino {
            ROOT => Err(FsError::IsDir),
            NULL => Ok(0),
            ZERO => {
                buf.fill(0);
                Ok(buf.len())
            }
            CONSOLE_INO => Err(FsError::Unsupported),
            KMSG => Ok(crate::console::klog::read(offset as usize, buf)),
            AUDIO => Ok(0),
            MIXER | NETCTL | CMDLINE => {
                let text = match ino {
                    MIXER => crate::drivers::hda::mixer_text(),
                    NETCTL => crate::netman::status_text(),
                    _ => alloc::format!(
                        "{}
",
                        crate::boot::cmdline()
                    ),
                };
                let b = text.as_bytes();
                let start = (offset as usize).min(b.len());
                let n = buf.len().min(b.len() - start);
                buf[..n].copy_from_slice(&b[start..start + n]);
                Ok(n)
            }
            MOUSE => {
                let mut n = 0;
                while n + 4 <= buf.len() {
                    let Some(m) = crate::input::pop_mouse() else {
                        break;
                    };
                    if m.abs.is_some() {
                        continue;
                    }
                    buf[n..n + 4].copy_from_slice(&[
                        m.buttons,
                        m.dx as u8,
                        m.dy as u8,
                        m.wheel as u8,
                    ]);
                    n += 4;
                }
                Ok(n)
            }
            POINTER => {
                const P: usize = velora_abi::pointer::PACKET;
                let mut n = 0;
                while n + P <= buf.len() {
                    let Some(m) = crate::input::pop_mouse() else {
                        break;
                    };
                    buf[n..n + P].copy_from_slice(&crate::input::packet(&m));
                    n += P;
                }
                Ok(n)
            }
            KEYBOARD => {
                const P: usize = velora_abi::key::PACKET;
                let mut n = 0;
                while n + P <= buf.len() {
                    let Some(ev) = crate::input::pop() else {
                        break;
                    };
                    buf[n..n + P].copy_from_slice(&crate::input::key_packet(&ev));
                    n += P;
                }
                Ok(n)
            }
            _ => {
                let d = self.disk(ino).ok_or(FsError::NotFound)?;
                let (lba, len) = Self::disk_range(&**d, offset, buf.len())?;
                if len > 0 {
                    d.read(lba, &mut buf[..len]).map_err(|_| FsError::Io)?;
                }
                Ok(len)
            }
        }
    }

    fn write(&mut self, ino: Ino, offset: u64, data: &[u8], _now: u64) -> Result<usize> {
        match ino {
            ROOT => Err(FsError::IsDir),
            NULL | ZERO => Ok(data.len()),
            CONSOLE_INO | KMSG | MOUSE | KEYBOARD | POINTER | CMDLINE => Err(FsError::Unsupported),
            AUDIO => match crate::drivers::hda::write(data) {
                None => Err(FsError::Io),
                Some(0) if !data.is_empty() => Err(FsError::Busy),
                Some(n) => Ok(n),
            },
            NETCTL => {
                let text = core::str::from_utf8(data).map_err(|_| FsError::Invalid)?;
                // A failed connect still took the command: the reason is
                // in the `error` line.
                crate::netman::command(text);
                Ok(data.len())
            }
            MIXER => {
                let text = core::str::from_utf8(data).map_err(|_| FsError::Invalid)?;
                if crate::drivers::hda::mixer_write(text) {
                    Ok(data.len())
                } else {
                    Err(FsError::Invalid)
                }
            }
            _ => {
                let d = self.disk(ino).ok_or(FsError::NotFound)?;
                let (lba, len) = Self::disk_range(&**d, offset, data.len())?;
                if len == 0 {
                    return Err(FsError::NoSpace);
                }
                d.write(lba, &data[..len]).map_err(|_| FsError::Io)?;
                Ok(len)
            }
        }
    }

    fn truncate(&mut self, _ino: Ino, _size: u64, _now: u64) -> Result<()> {
        Err(FsError::Invalid)
    }

    fn create(&mut self, _: Ino, _: &str, _: Kind, _: NewAttr, _: u64) -> Result<Ino> {
        Err(FsError::NotPermitted)
    }

    fn unlink(&mut self, _: Ino, _: &str, _: u64) -> Result<()> {
        Err(FsError::NotPermitted)
    }

    fn rename(&mut self, _: Ino, _: &str, _: Ino, _: &str, _: u64) -> Result<()> {
        Err(FsError::NotPermitted)
    }

    fn sync(&mut self) -> Result<()> {
        for d in &self.disks {
            d.flush().map_err(|_| FsError::Io)?;
        }
        Ok(())
    }
}
