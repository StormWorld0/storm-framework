use crate::prelude::*;


#[pymethods]
impl Socket {
    pub fn fileno(&self) -> PyResult<c_int> {
        if self.fd < 0 {
            let msgs = format_errno(EBADF, "fileno".to_string());
            return Err(PyOSError::new_err((EBADF, msgs)));
        }
        Ok(self.fd)
    }

    pub fn setblocking(&self, flag: bool) -> PyResult<()> {
        if self.fd < 0 {
            let msgs = format_errno(EBADF, "setblocking".to_string());
            return Err(PyOSError::new_err((EBADF, msgs)));
        }

        let fl = unsafe { libc::fcntl(self.fd, F_GETFL, 0) };
        if fl < 0 {
            let errno = take_errno();
            let msg = format_errno(errno, "setblocking".to_string());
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
            let msg = format_errno(errno, "setblocking".to_string());
            return Err(PyOSError::new_err((errno, msg)));
        }
        Ok(())
    }

    pub fn getblocking(&self) -> PyResult<bool> {
        if self.fd < 0 {
            let msgs = format_errno(EBADF, "getblocking".to_string());
            return Err(PyOSError::new_err((EBADF, msgs)));
        }

        let fl = unsafe { libc::fcntl(self.fd, F_GETFL, 0) };
        if fl < 0 {
            let errno = take_errno();
            let msg = format_errno(errno, "getblocking".to_string());
            return Err(PyOSError::new_err((errno, msg)));
        }
        Ok((fl & O_NONBLOCK) == 0)
    }
}
