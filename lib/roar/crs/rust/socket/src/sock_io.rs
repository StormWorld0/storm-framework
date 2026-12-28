use crate::prelude::*;
use pyo3::prelude::*;
use pyo3::buffer::PyBuffer;
use pyo3::exceptions::{PyBufferError, PyOSError};
use core::ptr::NonNull;
use libc::{c_int, c_void, size_t};


struct SendPtr(*const c_void);
unsafe impl Send for SendPtr {}

#[pymethods]
impl Socket {
    pub fn send(&self, _py: Python<'_>, data: Bound<'_, PyAny>, flags: i32) -> PyResult<isize> {
        if self.fd < 0 {
            return Err(PyOSError::new_err("FD socket is not available in func send"));
        }

        let buf = PyBuffer::<u8>::get(&data)?;
        if buf.item_size() != 1 || !buf.is_c_contiguous() {
            return Err(PyBufferError::new_err(
                "buffer must be contiguous byte-oriented data",
            ));
        }

        let fd = self.fd;
        let len = buf.len_bytes();
        let ptr = if len == 0 {
            SendPtr(NonNull::<u8>::dangling().as_ptr() as *const c_void)
        } else {
            SendPtr(buf.as_ptr() as *const c_void)
        };

        let sent = _py.detach(move || unsafe {
            libc::send(fd, ptr.0, len as size_t, flags as c_int)
        });

        drop(buf);
        if sent < 0 {
            return Err(PyOSError::new_err((take_errno(), "send failed")));
        }
        Ok(sent)
    }

    pub fn sendto(
        &self,
        _py: Python<'_>,
        data: Bound<'_, PyAny>,
        host: &str,
        port: u16,
        flowinfo: u32,
        scope_id: u32,
        flags: i32,
    ) -> PyResult<isize> {
        if self.fd < 0 {
            return Err(PyOSError::new_err("FD socket is not available in func sendto"));
        }

        let buf = PyBuffer::<u8>::get(&data)?;
        if buf.item_size() != 1 || !buf.is_c_contiguous() {
            return Err(PyBufferError::new_err(
                "buffer must be contiguous byte-oriented data",
            ));
        }

        let fd = self.fd;
        let len = buf.len_bytes();
        let ptr = if len == 0 {
            SendPtr(NonNull::<u8>::dangling().as_ptr() as *const c_void)
        } else {
            SendPtr(buf.as_ptr() as *const c_void)
        };

        let sa = match SockAddr::parse_v46(host, port, flowinfo, scope_id) {
            Ok(v) => v,
            Err(errno) => return Err(PyOSError::new_err((errno, "SockAddr parse failed"))),
        };
        let (addr_ptr, addr_len) = sa.as_ptr_len();

        let sent = _py.detach(move || unsafe {
            libc::sendto(fd, ptr.0, len as size_t, flags as c_int, addr_ptr, addr_len)
        });

        drop(buf);
        if sent < 0 {
            return Err(PyOSError::new_err((take_errno(), "sendto failed")));
        }
        Ok(sent)
    }
}
