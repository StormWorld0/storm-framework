use crate::prelude::*;
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyTuple, PyString};
use core::ptr::NonNull;
use core::mem::{size_of, zeroed};
use libc::{c_int, c_void, size_t, sockaddr_storage, socklen_t, sockaddr};


struct SendPtr(*const c_void);
unsafe impl Send for SendPtr {}

#[pymethods]
impl Socket {
    pub fn send(&self, data: &[u8], flags: Option<u32>) -> PyResult<isize> {
        if self.fd < 0 {
            return Err(PyOSError::new_err("FD socket is not available in func send"));
        }

        let flags = flags.unwrap_or(0) as i32;
        let fd = self.fd;
        let len = data.len() as size_t;
        let ptr = if data.is_empty() {
            SendPtr(NonNull::<u8>::dangling().as_ptr() as *const c_void)
        } else {
            SendPtr(data.as_ptr() as *const c_void)
        };

        let sent = unsafe {
            libc::send(fd, ptr.0, len, flags as c_int)
        };

        if sent < 0 {
            return Err(PyOSError::new_err((take_errno(), "send failed")));
        }
        Ok(sent)
    }

    pub fn recv(&self, _py: Python<'_>, bufsize: usize, flags: Option<u32>) -> PyResult<Py<PyBytes>> {
        if self.fd < 0 {
            return Err(PyOSError::new_err("FD socket is not available in func recv"));
        }
        
        if bufsize == 0 {
            return Ok(PyBytes::new(_py, &[]).unbind());
        }

        let flags = flags.unwrap_or(0) as i32;
        let len = bufsize;
        let mut buf = vec![0u8; len];
        
        let n = unsafe {
            libc::recv(self.fd, buf.as_mut_ptr() as *mut c_void, len as size_t, flags as c_int)
        };

        if n < 0 {
            return Err(PyOSError::new_err((take_errno(), "recv failed")));
        }
        
        let n = n as usize;
        Ok(PyBytes::new(_py, &buf[..n]).unbind())
    }

    pub fn sendto(
        &self,
        data: &[u8],
        host: &str,
        port: u16,
        flowinfo: Option<u32>,
        scope_id: Option<u32>,
        flags: Option<u32>,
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

        let flags = flags.unwrap_or(0) as i32;
        let flow = flowinfo.unwrap_or(0);
        let scope = scope_id.unwrap_or(0);
        let sa = match SockAddr::parse_v46(host, port, flow, scope) {
            Ok(v) => v,
            Err(errno) => return Err(PyOSError::new_err((errno, "SockAddr parse failed"))),
        };
        let (addr_ptr, addr_len) = sa.as_ptr_len();

        let sent = unsafe {
            libc::sendto(fd, ptr.0, len, flags as c_int, addr_ptr, addr_len)
        };

        if sent < 0 {
            return Err(PyOSError::new_err((take_errno(), "sendto failed")));
        }
        Ok(sent)
    }

    pub fn recvfrom(&self, _py: Python<'_>, bufsize: usize, flags: Option<u32>) -> PyResult<Py<PyAny>> {
        if self.fd < 0 {
            return Err(PyOSError::new_err("FD socket is not available in func recvfrom"));
        }

        let flags = flags.unwrap_or(0) as i32;
        let len = bufsize;
        let mut buf = vec![0u8; len];
        let mut storage: sockaddr_storage = unsafe { zeroed() };
        let mut addrlen = size_of::<sockaddr_storage>() as socklen_t;

        let n = unsafe {
            libc::recvfrom(self.fd, buf.as_mut_ptr() as *mut c_void, len as size_t, flags as c_int,
                           &mut storage as *mut sockaddr_storage as *mut sockaddr, &mut addrlen)
        };

        if n < 0 {
            return Err(PyOSError::new_err((take_errno(), "recvfrom failed")));
        }

        let n = n as usize;
        let payload = PyBytes::new(_py, &buf[..n]);
        let addr = parse_sockaddr(&storage, addrlen)?;

        // Conversion (String, u16) -> PyTuple -> Bound<'_, PyAny>
        let addr_py = PyTuple::new(
            _py,
            [
                PyString::new(_py, &addr.0).into_any(),
                addr.1.into_pyobject(_py)?.into_any(),
            ],
        )?;

        let tuple = PyTuple::new(_py, [payload.into_any(), addr_py.into_any()])?;
        Ok(tuple.into_any().unbind())
    }
}
