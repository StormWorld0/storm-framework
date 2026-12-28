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

        unsafe {
            match addr.ss_family as c_int {
                libc::AF_INET => {
                    let ipv4 = &*(&addr as *const _ as *const sockaddr_in);
                    let ip = Ipv4Addr::from(u32::from_be(ipv4.sin_addr.s_addr));
                    let port = u16::from_be(ipv4.sin_port);
                    Ok((ip.to_string(), port))
                }
                libc::AF_INET6 => {
                    let ipv6 = &*(&addr as *const _ as *const sockaddr_in6);
                    let ip = Ipv6Addr::from(ipv6.sin6_addr.s6_addr);
                    let port = u16::from_be(ipv6.sin6_port);
                    Ok((ip.to_string(), port))
                }
                _ => Err(PyOSError::new_err("Unsupported address family")),
            }
        }
    }
}
