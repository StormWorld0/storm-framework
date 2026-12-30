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

        let mut offset: usize = 0;
        while offset < len {
            let sent = _py.detach(move || unsafe {
                libc::send(fd, data_ptr as *const c_void, len, flags as c_int)
            });
            if sent > 0 {
                offset += sent as usize;
                continue;
            }
            if sent < 0 {
                let errno = take_errno();
                let msg = format_errno(errno, "sendall".to_string());
                return Err(PyOSError::new_err((errno, msg)));
            }
            if take_errno() == EINTR {
                continue;
            }
        }
        
        if self.timeout.is_some() {
            self.defer_timeout(libc::SO_SNDTIMEO)?;
        }
        
        Ok(offset)
    }

    pub fn sendfile(
        &self,
        _py: Python<'_>,
        file: &Bound<'_, PyAny>,
        offset: Option<u64>,
        count: usize,
    ) -> PyResult<isize> {
        if self.fd < 0 {
            return Err(PyOSError::new_err("FD socket is not available in func sendfile"));
        }
        let out_fd = self.fd;
        let in_fd = extract_fd(file)?;

        let mut cur_offset: Option<off_t> = match offset {
            Some(off) if off < 0 => return Err(PyValueError::new_err("offset must be non-negative")),
            Some(off) => Some(off as off_t),
            None => None,
        };
        let has_offset = cur_offset.is_some(); // boolean 
        let mut off_local = cur_offset.unwrap_or(0); // mulai dari
        let mut remain = count; // batas asli
        const chunk = remain.min(0x7fff_f000) as size_t; // batas aturan
        
        let mut total: usize = 0; // jumlah yang terkirim
        while total < chunk {
            let sent = _py.detach(move || unsafe {
                let off_ptr: *mut off_t = if has_offset {
                    &mut off_local
                } else {
                    std::ptr::null_mut()
                };
                libc::sendfile(out_fd, in_fd, off_ptr, chunk)
            });
            if sent > 0 {
                total += sent;
                continue;
            }
            if take_errno == EINTR {
                continue;
            }
            if sent < 0 {
                let errno = take_errno();
                let msg = format_errno(errno, "sendfile".to_string());
                return Err(PyOSError::new_err((errno, msg)));
            }
        }
        
        if self.timeout.is_some() {
            self.defer_timeout(libc::SO_SNDTIMEO)?;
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
