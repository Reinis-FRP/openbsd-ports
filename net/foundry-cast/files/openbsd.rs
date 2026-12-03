//! Ledger HID device access on OpenBSD.
use super::NativeTransportError;
use std::{
    ffi::{c_char, c_int},
    fs::{self, File, OpenOptions},
    io::{self, Read},
    os::{fd::AsRawFd, unix::fs::FileTypeExt},
};

#[link(name = "ledger_uhid", kind = "static")]
#[link(name = "usbhid")]
unsafe extern "C" {
    fn agave_ledger_product(
        fd: c_int,
        vendor: u16,
        model: *mut c_char,
        serial: *mut c_char,
        size: usize,
    ) -> c_int;
    fn agave_ledger_wait(fd: c_int, timeout_ms: c_int) -> c_int;
}

pub(super) fn devices() -> io::Result<impl Iterator<Item = File>> {
    Ok(fs::read_dir("/dev")?.filter_map(|entry| {
        let entry = entry.ok()?;
        let name = entry.file_name();
        let unit = name.to_str()?.strip_prefix("uhid")?;
        if unit.is_empty()
            || !unit.bytes().all(|b| b.is_ascii_digit())
            || !entry.file_type().ok()?.is_char_device()
        {
            return None;
        }
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .open(entry.path())
            .ok()?;
        // Probe the same exclusive handle used for the entire APDU exchange.
        let mut model = [0; 128];
        let mut serial = [0; 128];
        let product = unsafe {
            agave_ledger_product(
                file.as_raw_fd(),
                0x2c97,
                model.as_mut_ptr(),
                serial.as_mut_ptr(),
                model.len(),
            )
        };
        (product >= 0).then_some(file)
    }))
}

pub(super) fn read_report(file: &mut File, buf: &mut [u8]) -> Result<usize, NativeTransportError> {
    // Leave time for confirmation on the device. Never retransmit a signing request.
    match unsafe { agave_ledger_wait(file.as_raw_fd(), 120_000) } {
        -1 => Err(io::Error::last_os_error().into()),
        0 => Err(io::Error::new(io::ErrorKind::TimedOut, "Ledger did not respond").into()),
        _ => {
            let count = file.read(buf)?;
            if count != buf.len() {
                return Err(NativeTransportError::Comm("Incomplete Ledger HID report"));
            }
            Ok(count)
        }
    }
}
