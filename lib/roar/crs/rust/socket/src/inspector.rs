use crate::prelude::*;
use pyo3::prelude::*;
use std::mem::size_of;
use std::net::{Ipv4Addr, Ipv6Addr};
use libc::{c_int, sockaddr, socklen_t, sockaddr_storage, sockaddr_in6, sockaddr_in};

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
            return Err(PyOSError::new_err((take_errno(), "getpeername failed")));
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
            return Err(PyOSError::new_err((take_errno(), "getsockname failed")));
        }

        let (ip, port) = parse_sockaddr(&addr, addr_len)?;
        Ok((ip, port))
    }
}
