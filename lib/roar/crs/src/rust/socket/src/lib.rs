use crate::r#struct::socket;
use crate::parse::SockAddr;
use pyo3::prelude::*;
use libc::{c_int, sa_family_t, sockaddr, sockaddr_in, sockaddr_in6, socklen_t};
use std::io;
use std::mem::{size_of, zeroed};
use std::net::IpAddr;

#[inline]
fn last_errno() -> c_int {
    io::Error::last_os_error()
        .raw_os_error()
        .unwrap_or(libc::EINVAL)
}

#[pymethods]
impl socket {
    #[new]
    pub fn new(family: i32, stype: i32, proto: i32) -> PyResult<Self> {
        let fd = unsafe {
            libc::socket(family as c_int, stype as c_int, proto as c_int)
        };
        if fd < 0 {
            return Err(pyo3::exceptions::PyOSError::new_err(last_errno()));
        }
        Ok(Self { fd })
    }

    pub fn bind(
        &self,
        ip: &str,
        port: u16,
        flowinfo: u32,
        scope_id: u32,
    ) -> c_int {
        let sa = match SockAddr::parse(ip, port, flowinfo, scope_id) {
            Ok(v) => v,
            Err(e) => return e,
        };
        let (ptr, len) = sa.as_ptr_len();
        let rc = unsafe { libc::bind(self.fd, ptr, len) };
        if rc < 0 { last_errno() } else { 0 }
    }

    pub fn listen(&self, backlog: i32) -> c_int {
        let rc = unsafe { libc::listen(self.fd, backlog as c_int) };
        if rc < 0 { last_errno() } else { 0 }
    }

    pub fn close(&mut self) -> c_int {
        if self.fd < 0 {
            return 0;
        }
        let rc = unsafe { libc::close(self.fd) };
        self.fd = -1;
        if rc < 0 { last_errno() } else { 0 }
    }

    pub fn fileno(&self) -> c_int {
        self.fd
    }
}
