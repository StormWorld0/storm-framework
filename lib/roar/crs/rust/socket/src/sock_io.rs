use crate::prelude::*;
use core::ptr::NonNull;
use core::mem::{size_of, zeroed};


struct SendPtr(*const c_void);
unsafe impl Send for SendPtr {}

#[pymethods]
impl Socket {

    #[pyo3(signature = (data, flags=0))]
    pub fn sendall(&self, _py: Python<'_>, data: &[u8], flags: u32) -> PyResult<isize> {
        if self.fd < 0 {
            return Err(PyOSError::new_err("FD socket is not available in func sendall"));
        }

        let fd = self.fd;
        let len = data.len() as size_t;
        let ptr = if data.is_empty() {
            SendPtr(NonNull::<u8>::dangling().as_ptr() as *const c_void)
        } else {
            SendPtr(data.as_ptr() as *const c_void)
        };
        let data_ptr = ptr.0 as usize;

        if self.timeout.is_some() {
            self.setlimit_timeout(libc::SO_SNDTIMEO)?;
        }

        let mut offset: isize = 0;
        while offset < len.try_into().unwrap() {
            let sent = _py.detach(move || unsafe {
                libc::send(fd, data_ptr as *const c_void, len, flags as c_int)
            });
            if sent > 0 {
                offset += sent as isize;
                continue;
            }
            if sent < 0 {
                offset += sent as isize;
                break;
            }
            let errno = take_errno();
            if errno == EINTR {
                continue;
            }
        }
        
        if self.timeout.is_some() {
            self.defer_timeout(libc::SO_SNDTIMEO)?;
        }

        if offset < 0 {
            let errno = take_errno();
            let msg = format_errno(errno, "sendall".to_string());
            return Err(PyOSError::new_err((errno, msg)));
        }
        Ok(offset)
    }
    
    #[pyo3(signature = (data, flags=0))]
    pub fn send(&self, _py: Python<'_>, data: &[u8], flags: u32) -> PyResult<isize> {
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
        let data_ptr = ptr.0 as usize;

        if self.timeout.is_some() {
            self.setlimit_timeout(libc::SO_SNDTIMEO)?;
        }
        let sent = _py.detach(move || unsafe {
            libc::send(fd, data_ptr as *const c_void, len, flags as c_int)
        });
        if self.timeout.is_some() {
            self.defer_timeout(libc::SO_SNDTIMEO)?;
        }

        if sent < 0 {
            let errno = take_errno();
            let msg = format_errno(errno, "send".to_string());
            return Err(PyOSError::new_err((errno, msg)));
        }
        Ok(sent)
    }

    #[pyo3(signature = (bufsize=4096, flags=0))]
    pub fn recv(&self, _py: Python<'_>, bufsize: usize, flags: u32) -> PyResult<Py<PyBytes>> {
        if self.fd < 0 {
            return Err(PyOSError::new_err("FD socket is not available in func recv"));
        }
        
        if bufsize == 0 {
            return Ok(PyBytes::new(_py, &[]).unbind());
        }

        let fd = self.fd;
        let len = bufsize;

        if self.timeout.is_some() {
            self.setlimit_timeout(libc::SO_RCVTIMEO)?;
        }
        let (n, buf) = _py.detach(move || unsafe {
            let mut buf = vec![0u8; len];
            let n = libc::recv(fd, buf.as_mut_ptr() as *mut c_void, 
                               len as size_t, flags as c_int);
            (n, buf)
        });
        if self.timeout.is_some() {
            self.defer_timeout(libc::SO_RCVTIMEO)?;
        }

        if n < 0 {
            let errno = take_errno();
            let msg = format_errno(errno, "recv".to_string());
            return Err(PyOSError::new_err((errno, msg)));
        }
        
        let n = n as usize;
        Ok(PyBytes::new(_py, &buf[..n]).unbind())
    }

    #[pyo3(signature = (data, address, flags=0))]
    pub fn sendto(
        &self,
        _py: Python<'_>,
        data: &[u8],
        address: &Bound<'_, PyTuple>,
        flags: u32,
    ) -> PyResult<isize> {
        if self.fd < 0 {
            return Err(PyOSError::new_err("FD socket is not available in func sendto"));
        }

        let (host, port, flow, scope) = parse_args(_py, address, self)?;

        let sa = match SockAddr::parse_v46(host.as_str(), port, flow, scope) {
            Ok(v) => v,
            Err(errno) => return Err(PyOSError::new_err((errno, "SockAddr parse failed"))),
        };
        let (addr_ptr, addr_len) = sa.as_ptr_len();

        let fd = self.fd;
        let len = data.len() as size_t;
        let ptr = if data.is_empty() {
            SendPtr(NonNull::<u8>::dangling().as_ptr() as *const c_void)
        } else {
            SendPtr(data.as_ptr() as *const c_void)
        };
        let addr_bits = addr_ptr as usize;
        let data_ptr = ptr.0 as usize;

        if self.timeout.is_some() {
            self.setlimit_timeout(libc::SO_SNDTIMEO)?;
        }
        let sent = _py.detach(move || unsafe {
            libc::sendto(fd, data_ptr as *const c_void, len, flags as c_int, 
                         addr_bits as *const sockaddr, addr_len)
        });
        if self.timeout.is_some() {
            self.defer_timeout(libc::SO_SNDTIMEO)?;
        }
        
        if sent < 0 {
            let errno = take_errno();
            let msg = format_errno(errno, "sendto".to_string());
            return Err(PyOSError::new_err((errno, msg)));
        }
        Ok(sent)
    }

    #[pyo3(signature = (bufsize=4096, flags=0))]
    pub fn recvfrom(&self, _py: Python<'_>, bufsize: usize, flags: u32) -> PyResult<(Py<PyBytes>, (String, u16))> {
        if self.fd < 0 {
            return Err(PyOSError::new_err("FD socket is not available in func recvfrom"));
        }

        let fd = self.fd;
        let len = bufsize;

        if self.timeout.is_some() {
            self.setlimit_timeout(libc::SO_RCVTIMEO)?;
        }
        let (n, buf, addrs, addr_len) = _py.detach(move || unsafe {
            let mut buf = vec![0u8; len];
            let mut addrs: sockaddr_storage = zeroed();
            let mut addr_len = size_of::<sockaddr_storage>() as socklen_t;
            let n = libc::recvfrom(
                fd, buf.as_mut_ptr() as *mut c_void, 
                len as size_t, flags as c_int,
                &mut addrs as *mut _ as *mut sockaddr, &mut addr_len,
            );
            (n, buf, addrs, addr_len)
        });
        if self.timeout.is_some() {
            self.defer_timeout(libc::SO_RCVTIMEO)?;
        }

        if n < 0 {
            let errno = take_errno();
            let msg = format_errno(errno, "recvfrom".to_string());
            return Err(PyOSError::new_err((errno, msg)));
        }

        let n = n as usize;
        let payload = PyBytes::new(_py, &buf[..n]);
        let addr = parse_sockaddr(&addrs, addr_len)?;
        Ok((payload.unbind(), addr))
    }
}
