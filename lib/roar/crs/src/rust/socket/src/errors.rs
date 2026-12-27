use libc::c_int;
use io::Error::last_os_error;

#[inline]
fn take_errno() -> c_int {
    last_os_error()
    .raw_os_error()
    .unwrap_or(0)
}
