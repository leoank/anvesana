//! What a record says about the host it was made on: name, kernel and the local time.

use std::ffi::CStr;

/// The host name in lower case, as the Python suite's `hostname()` gives it.
pub fn hostname() -> String {
    let mut buf = [0u8; 256];
    let ok = unsafe { libc::gethostname(buf.as_mut_ptr() as *mut libc::c_char, buf.len()) } == 0;
    if !ok {
        return "unknown".into();
    }
    let name = CStr::from_bytes_until_nul(&buf).map(|c| c.to_string_lossy().into_owned()).unwrap_or_default();
    name.to_lowercase()
}

/// The kernel release (`uname -r`).
pub fn kernel() -> Option<String> {
    let mut u: libc::utsname = unsafe { std::mem::zeroed() };
    if unsafe { libc::uname(&mut u) } != 0 {
        return None;
    }
    Some(unsafe { CStr::from_ptr(u.release.as_ptr()) }.to_string_lossy().into_owned())
}

/// `linux`, `macos` or the target OS name: the `<os>` part of record identities.
pub fn os_tag() -> &'static str {
    std::env::consts::OS
}

/// The local time now as (`YYYY-MM-DD_HHMMSS` for identities, RFC 3339 with the UTC offset).
pub fn local_now() -> (String, String) {
    let t = unsafe { libc::time(std::ptr::null_mut()) };
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    unsafe { libc::localtime_r(&t, &mut tm) };
    let (y, mo, d, h, mi, s) = (tm.tm_year + 1900, tm.tm_mon + 1, tm.tm_mday, tm.tm_hour, tm.tm_min, tm.tm_sec);
    let off = tm.tm_gmtoff / 60;
    let sign = if off < 0 { '-' } else { '+' };
    (
        format!("{y:04}-{mo:02}-{d:02}_{h:02}{mi:02}{s:02}"),
        format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}{sign}{:02}:{:02}", off.abs() / 60, off.abs() % 60),
    )
}

#[cfg(test)]
mod tests {
    #[test]
    fn local_now_shapes() {
        let (id, iso) = super::local_now();
        assert_eq!(id.len(), 17);
        assert_eq!(&id[10..11], "_");
        assert_eq!(iso.len(), 25);
        assert!(!super::hostname().is_empty());
    }
}
