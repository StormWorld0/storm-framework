use crate::prelude::*;
use std::mem::size_of;

#[pymethods]
impl Socket {
    pub fn getpeername(&self) -> PyResult<(String, u16)> {
        if self.fd < 0 {
            let msgs = format_errno(EBADF, "getpeername".to_string());
            return Err(PyOSError::new_err((EBADF, msgs)));
        }
        
        let mut addr: sockaddr_storage = unsafe {
            std::mem::zeroed()
        };
        let mut addr_len = size_of::<sockaddr_storage>() as socklen_t;

        let rc = unsafe {
            libc::getpeername(self.fd, &mut addr as *mut _ as *mut sockaddr, &mut addr_len)
        };

        if rc < 0 {
            let errno = take_errno();
            let msg = format_errno(errno, "getpeername".to_string());
            return Err(PyOSError::new_err((errno, msg)));
        }
        let (ip, port) = parse_sockaddr(&addr, addr_len)?;
        Ok((ip, port))
    }

    pub fn getsockname(&self) -> PyResult<(String, u16)> {
        if self.fd < 0 {
            let msgs = format_errno(EBADF, "getsockname".to_string());
            return Err(PyOSError::new_err((EBADF, msgs)));
        }

        let mut addr: sockaddr_storage = unsafe {
            std::mem::zeroed()
        };
        let mut addr_len = size_of::<sockaddr_storage>() as socklen_t;

        let rc = unsafe {
            libc::getsockname(self.fd, &mut addr as *mut _ as *mut sockaddr, &mut addr_len)
        };

        if rc < 0 {
            let errno = take_errno();
            let msg = format_errno(errno, "getsockname".to_string());
            return Err(PyOSError::new_err((errno, msg)));
        }

        let (ip, port) = parse_sockaddr(&addr, addr_len)?;
        Ok((ip, port))
    }
}
