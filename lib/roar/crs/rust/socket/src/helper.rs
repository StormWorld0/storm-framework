use crate::prelude::*;


pub fn setcloexec(fd: c_int) -> PyResult<()> {
    let fl = unsafe { libc::fcntl(fd, F_GETFL, 0) };
    if fl < 0 {
        let errno = take_errno();
        let msg = format_errno(errno, "fcntl(F_GETFL) cloexec".to_string());
        return Err(PyOSError::new_err((errno, msg)));
    }

    let rc = unsafe { libc::fcntl(fd, F_SETFL, fl | FD_CLOEXEC) };
    if rc < 0 {
        let errno = take_errno();
        let msg = format_errno(errno, "fcntl(F_SETFL) cloexec".to_string());
        return Err(PyOSError::new_err((errno, msg)));
    }
    Ok(())
}
