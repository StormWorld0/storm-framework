use crate::prelude::*;
use pyo3::prelude::*;
use core::ptr::NonNull;
use libc::{c_int, c_void, size_t};


struct SendPtr(*const c_void);
unsafe impl Send for SendPtr {}

#[pymethods]
impl Socket {
    pub fn send(&self, _py: Python<'_>, data: &[u8], flags: i32) -> PyResult<isize> {
        if self.fd < 0 {
            return Err(PyOSError::new_err("FD socket is not available in func send"));
        }

        let fd = self.fd;
        let len = data.len() as size_t;
        let ptr = if data.is_empty() {
            SendPtr(NonNull::<u8>::dangling().as_ptr() as *const c_void)
        } else {
            SendPtr(data.as_ptr() as *const c_void)
        };

        let sent = _py.detach(move || unsafe {
            libc::send(fd, ptr.0, len, flags as c_int)
        });

        if sent < 0 {
            return Err(PyOSError::new_err((take_errno(), "send failed")));
        }
        Ok(sent)
    }

    pub fn sendto(
        &self,
        _py: Python<'_>,
        data: &[u8],
        host: &str,
        port: u16,
        flowinfo: u32,
        scope_id: u32,
        flags: i32,
    ) -> PyResult<isize> {
        if self.fd < 0 {
            return Err(PyOSError::new_err("FD socket is not available in func sendto"));
        }

        let fd = self.fd;
        let len = data.len() as size_t;
        let ptr = if data.is_empty() {
            SendPtr(NonNull::<u8>::dangling().as_ptr() as *const c_void)
        } else {
            SendPtr(data.as_ptr() as *const c_void)
        };

        let sa = match SockAddr::parse_v46(host, port, flowinfo, scope_id) {
            Ok(v) => v,
            Err(errno) => return Err(PyOSError::new_err((errno, "SockAddr parse failed"))),
        };
        let (addr_ptr, addr_len) = sa.as_ptr_len();

        let sent = _py.detach(move || unsafe {
            libc::sendto(fd, ptr.0, len, flags as c_int, addr_ptr, addr_len)
        });

        if sent < 0 {
            return Err(PyOSError::new_err((take_errno(), "sendto failed")));
        }
        Ok(sent)
    }
}
