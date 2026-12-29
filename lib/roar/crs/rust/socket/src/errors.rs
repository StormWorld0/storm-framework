use libc::c_int;
use std::io::*;

#[inline]
pub fn take_errno() -> c_int {
    Error::last_os_error()
        .raw_os_error()
        .unwrap_or(0)
}

#[inline]
pub fn format_errno(errno: c_int, msg: String) -> String {
    let os_msg = Error::from_raw_os_error(errno).to_string();
    format!("{msg} : {os_msg}")
}
