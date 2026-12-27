use libc::c_int;
use std::io::Error;

#[inline]
pub fn take_errno() -> c_int {
    Error::last_os_error()
        .raw_os_error()
        .unwrap_or(0)
}
