use crate::prelude::*;
use std::mem::size_of;
use libc::{sockaddr, socklen_t, sockaddr_storage};

#[pymethods]
impl Socket {
    pub fn getpeername(&self) -> PyResult<(String, u16)> {
        if self.fd < 0 {
            return Err(PyOSError::new_err("FD socket is not available in func getpeername"));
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
            return Err(PyOSError::new_err("FD socket is not available in func getsockname"));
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
