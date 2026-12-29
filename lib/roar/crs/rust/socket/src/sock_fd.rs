use crate::prelude::*;
use libc::{c_int, F_GETFL, F_SETFL, O_NONBLOCK};


#[pymethods]
impl Socket {
    pub fn fileno(&self) -> PyResult<c_int> {
        if self.fd < 0 {
            return Err(PyOSError::new_err("FD socket is not available in func fileno"));
        }
        Ok(self.fd)
    }

    pub fn setblocking(&self, flag: bool) -> PyResult<()> {
        if self.fd < 0 {
            return Err(PyOSError::new_err("FD socket is not available in func setblocking"));
        }

        let fl = unsafe { libc::fcntl(self.fd, F_GETFL, 0) };
        if fl < 0 {
            let errno = take_errno();
            let msg = format_errno(errno, "fcntl(F_GETFL) setblocking".to_string());
            return Err(PyOSError::new_err((errno, msg)));
        }

        let new_flags = if flag {
            fl & !O_NONBLOCK
        } else {
            fl | O_NONBLOCK
        };

        let rc = if new_flags != fl {
            unsafe { libc::fcntl(self.fd, F_SETFL, new_flags) }
        } else {
            0
        };
        if rc < 0 {
            let errno = take_errno();
            let msg = format_errno(errno, "fcntl(F_SETFL) setblocking".to_string());
            return Err(PyOSError::new_err((errno, msg)));
        }
        Ok(())
    }

    pub fn getblocking(&self) -> PyResult<bool> {
        if self.fd < 0 {
            return Err(PyOSError::new_err("FD socket is not available in func getblocking"));
        }

        let fl = unsafe { libc::fcntl(self.fd, F_GETFL, 0) };
        if fl < 0 {
            let errno = take_errno();
            let msg = format_errno(errno, "fcntl(F_GETFL) getblocking".to_string());
            return Err(PyOSError::new_err((errno, msg)));
        }
        Ok((fl & O_NONBLOCK) == 0)
    }
}
