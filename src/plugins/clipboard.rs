// wayland clipboard plugin

use anyhow::{Result, anyhow};
use std::io::Read;
use wl_clipboard_rs::copy::{MimeType, Options, Source};
use wl_clipboard_rs::paste::{ClipboardType, MimeType as PasteMimeType, Seat, get_contents};

pub fn read_text() -> Result<Option<String>> {
    match get_contents(ClipboardType::Regular, Seat::Unspecified, PasteMimeType::Text) {
        Ok((mut pipe, _)) => {
            let mut s = String::new();
            pipe.read_to_string(&mut s)?;
            Ok(Some(s))
        }
        Err(wl_clipboard_rs::paste::Error::NoSeats)
        | Err(wl_clipboard_rs::paste::Error::ClipboardEmpty)
        | Err(wl_clipboard_rs::paste::Error::NoMimeType) => Ok(None),
        Err(e) => Err(anyhow!("clipboard read failed: {e}")),
    }
}

pub fn write_text(s: &str) -> Result<()> {
    let opts = Options::new();
    opts.copy(Source::Bytes(s.as_bytes().into()), MimeType::Text)?;
    Ok(())
}
