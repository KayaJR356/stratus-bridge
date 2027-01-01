//! WinHTTP ile güvenli (HTTPS) indirme.
use crate::i18n::{tr, trf};
use crate::win::w;
use sha2::{Digest, Sha256};
use std::{fmt, io::Read, ptr};
use windows_sys::Win32::Foundation::GetLastError;
use windows_sys::Win32::Networking::WinHttp::*;

pub enum Error {
    /// Bağlantı hatası, Windows kodu
    Link(u32),
    Http(u32),
    TooBig,
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Error::Link(c) => f.write_str(&trf("Bağlanılamadı. İnternet bağlantını kontrol edip tekrar dene. (kod {})", &[c])),
            Error::Http(c) => f.write_str(&trf("Sunucu yanıt vermedi (HTTP {}). Biraz sonra tekrar dene.", &[c])),
            Error::TooBig => f.write_str(tr("İnen dosya beklenenden farklı, işlem durduruldu.")),
        }
    }
}

struct Net(*mut core::ffi::c_void);
impl Drop for Net {
    fn drop(&mut self) {
        unsafe { WinHttpCloseHandle(self.0) };
    }
}
fn link() -> Error {
    Error::Link(unsafe { GetLastError() })
}
fn net(h: *mut core::ffi::c_void) -> Result<Net, Error> {
    if h.is_null() { Err(link()) } else { Ok(Net(h)) }
}

/// Yalnızca geliştirme: yerel deneme sunucusu (kapı numarası)
fn test_port() -> Option<u16> {
    if cfg!(feature = "selftest") { std::env::var("STRATUS_KAPI").ok()?.parse().ok() } else { None }
}

/// `size` beklenen en büyük boydur; ilerleme de ona göre hesaplanır.
pub fn get(host: &str, path: &str, size: usize, progress: impl Fn(f32)) -> Result<Vec<u8>, Error> {
    let (host, port, flags) = match test_port() {
        Some(p) => ("127.0.0.1", p, 0),
        None => (host, INTERNET_DEFAULT_HTTPS_PORT, WINHTTP_FLAG_SECURE),
    };
    unsafe {
        let s = net(WinHttpOpen(w("StratusBridge").as_ptr(), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, ptr::null(), ptr::null(), 0))?;
        WinHttpSetTimeouts(s.0, 15_000, 15_000, 30_000, 30_000);
        let c = net(WinHttpConnect(s.0, w(host).as_ptr(), port, 0))?;
        let r = net(WinHttpOpenRequest(c.0, w("GET").as_ptr(), w(path).as_ptr(), ptr::null(), ptr::null(), ptr::null(), flags))?;
        if WinHttpSendRequest(r.0, ptr::null(), 0, ptr::null(), 0, 0, 0) == 0 || WinHttpReceiveResponse(r.0, ptr::null_mut()) == 0 {
            return Err(link());
        }
        let (mut code, mut len) = (0u32, 4u32);
        WinHttpQueryHeaders(r.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, ptr::null(), &mut code as *mut _ as *mut _, &mut len, ptr::null_mut());
        if code != 200 {
            return Err(Error::Http(code));
        }
        let mut out = Vec::new();
        let mut buf = vec![0u8; 64 * 1024];
        loop {
            let mut n = 0u32;
            if WinHttpReadData(r.0, buf.as_mut_ptr() as *mut _, buf.len() as u32, &mut n) == 0 {
                return Err(link());
            }
            if n == 0 {
                return Ok(out);
            }
            out.extend_from_slice(&buf[..n as usize]);
            if out.len() > size {
                return Err(Error::TooBig);
            }
            progress(out.len() as f32 / size as f32);
        }
    }
}

pub fn sha256_is(mut r: impl Read, hex: &str) -> bool {
    let mut h = Sha256::new();
    std::io::copy(&mut r, &mut h).is_ok() && h.finalize().iter().map(|b| format!("{b:02x}")).collect::<String>() == hex
}
