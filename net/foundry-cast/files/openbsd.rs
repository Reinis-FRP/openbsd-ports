//! Ledger HID device access on OpenBSD.
use super::{
    hid::{read_response_apdu, write_apdu},
    NativeTransportError,
};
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

fn ready(file: &File, timeout_ms: i32) -> io::Result<bool> {
    match unsafe { agave_ledger_wait(file.as_raw_fd(), timeout_ms) } {
        -1 => Err(io::Error::last_os_error()),
        n => Ok(n > 0),
    }
}

pub(super) fn read_report(
    file: &mut File,
    buf: &mut [u8],
    timeout_ms: i32,
) -> Result<usize, NativeTransportError> {
    if !ready(file, timeout_ms)? {
        return Err(io::Error::new(io::ErrorKind::TimedOut, "Ledger did not respond").into());
    }
    let count = file.read(buf)?;
    if count != buf.len() {
        return Err(NativeTransportError::Comm("Incomplete Ledger HID report"));
    }
    Ok(count)
}

pub(super) fn exchange(
    file: &mut File,
    channel: u16,
    request: &[u8],
) -> Result<Vec<u8>, NativeTransportError> {
    const DISCOVERY_MS: i32 = 5000;
    // Ethereum GET APP CONFIGURATION (no command data).
    const CONFIG: &[u8] = &[0xe0, 0x06, 0, 0, 0];

    // Cast reads the address with GET PUBLIC KEY, P1=non-confirm, P2=no chain code.
    // All other commands, including signing, use the normal confirmation timeout.
    if !request.starts_with(&[0xe0, 0x02, 0, 0]) {
        write_apdu(file, channel, request)?;
        return read_response_apdu(file, channel, 120_000);
    }

    for (retries, wait_ms) in [1000, 1000, DISCOVERY_MS].into_iter().enumerate() {
        write_apdu(file, channel, CONFIG)?;
        if !ready(file, wait_ms)? {
            continue;
        }
        let config = read_response_apdu(file, channel, DISCOVERY_MS)?;
        if !config.ends_with(&[0x90, 0]) {
            return Ok(config); // Preserve the device's status word.
        }
        // The Ethereum app returns one flags byte and three version bytes.
        if config.len() != 6 {
            return Err(NativeTransportError::Comm(
                "Invalid Ethereum app configuration reply",
            ));
        }

        write_apdu(file, channel, request)?;
        // The ordered input pipe may still contain one config reply per retry.
        // Match entire APDUs; the Ethereum public key spans multiple HID reports.
        let mut reply = read_response_apdu(file, channel, DISCOVERY_MS)?;
        for _ in 0..retries {
            if reply != config {
                break;
            }
            reply = read_response_apdu(file, channel, DISCOVERY_MS)?;
        }
        if reply == config {
            return Err(NativeTransportError::Comm(
                "Unexpected extra Ledger configuration reply",
            ));
        }
        return Ok(reply);
    }
    Err(io::Error::new(
        io::ErrorKind::TimedOut,
        "no Ethereum app configuration reply after three attempts",
    )
    .into())
}

#[cfg(test)]
#[path = "openbsd_test.rs"]
mod tests;
