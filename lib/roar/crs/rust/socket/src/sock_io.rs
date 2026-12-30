use crate::prelude::*;
use core::ptr::NonNull;
use core::mem::{size_of, zeroed};


struct SendPtr(*const c_void);
unsafe impl Send for SendPtr {}

#[pymethods]
impl Socket {

    /// Sendall -> Loops bytes until the end and returns the number of successfully sent bytes.
    /// This function has 2 arguments (data, flags=0).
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

        let mut total: usize = 0;
        while total < len {
            let sent = _py.detach(move || unsafe {
                libc::send(fd, data_ptr as *const c_void, len, flags as c_int)
            });
            if sent > 0 {
                total += sent as usize;
                continue;
            }
            if sent == 0 {
                break;
            }
            let errno = take_errno();
            if errno == EINTR {
                continue;
            }
            let msg = format_errno(errno, "sendall".to_string());
            return Err(PyOSError::new_err((errno, msg)));
        }
        
        if self.timeout.is_some() {
            self.defer_timeout(libc::SO_SNDTIMEO)?;
        }
        
        Ok(total as isize)
    }

    /// Sendfileall -> Performs byte file sending with loop until finished
    /// completed in the sense of conforming to the offset and count implementations.
    /// The first argument `file` can contain a socket object or a socket fd!
    /// If `offset = None` then it will use the current file descriptor position!
    /// If `count = 0` then it will only send 0 bytes!
    #[pyo3(signature = (file, offset=None, count=0))]
    pub fn sendfileall(&self, _py: Python<'_>, file: &Bound<'_, PyAny>, offset: Option<u64>, count: usize) -> PyResult<isize> {
        if self.fd < 0 {
            return Err(PyOSError::new_err("FD socket is not available in func sendfileall"));
        }
        let out_fd = self.fd;
        let in_fd = extract_fd(file)?;

        if self.timeout.is_some() {
            self.setlimit_timeout(libc::SO_SNDTIMEO)?;
        }

        let has_offset = offset.is_some();
        let mut off_local: off_t = offset.unwrap_or(0) as off_t;
        let mut remain = count;
        let mut total: usize = 0;

        loop {
            let to_send = if remain == 0 {
                break;
            } else {
                remain.min(0x7fff_f000_usize)
            };

            let mut off_arg = off_local;
            let sent = _py.detach(|| unsafe {
                let off_ptr: *mut off_t = if has_offset {
                    &mut off_arg
                } else {
                    std::ptr::null_mut()
                };
                libc::sendfile(out_fd, in_fd, off_ptr, to_send as size_t)
            });

            if sent == 0 {
                break;
            }
            let errno = take_errno();
            if errno == EINTR {
                continue;
            }
            if sent < 0 {
                let msg = format_errno(errno, "sendfileall".to_string());
                return Err(PyOSError::new_err((errno, msg)));
            }

            let n = sent as usize;
            total += n;
            if has_offset {
                off_local = off_arg;
            }
            if count > 0 {
                remain -= n;
            }
        }

        if self.timeout.is_some() {
            self.defer_timeout(libc::SO_SNDTIMEO)?;
        }

        Ok(total.min(isize::MAX as usize) as isize)
    }

    /// Sendfile -> Perform file transfer and do not perform loop operations!
    /// This function will return a tuple `(sent, offset)` sent representing the amount successfully sent 
    /// and offset represents the updated offset!
    ///
    /// The sendfile parameter has 3 arguments `file, offset, count`
    /// `file` Can accept socket objects that have fileno() or socket fd number!
    /// `offset` If None then it will use the current file descriptor position!
    /// `count` If 0 then it will only send 0 bytes!
    #[pyo3(signature = (file, offset=None, count=0))]
    pub fn sendfile(
        &self,
        _py: Python<'_>, 
        file: &Bound<'_, PyAny>, 
        offset: Option<u64>, 
        count: usize,
    ) -> PyResult<(isize, Option<off_t>)> {
        if self.fd < 0 {
            return Err(PyOSError::new_err("FD socket is not available in func sendfile"));
        }
        let out_fd = self.fd;
        let in_fd = extract_fd(file)?;

        let off_bool = offset.is_some();
        let mut offset_t: off_t = offset.unwrap_or(0) as off_t;
        let to_send = if count == 0 {
            0
        } else {
            count.min(0x7fff_f000_usize)
        };

        if self.timeout.is_some() {
            self.setlimit_timeout(libc::SO_SNDTIMEO)?;
        }
        let sent = _py.detach(|| unsafe {
            let off_ptr: *mut off_t = if off_bool {
                &mut offset_t
            } else {
                std::ptr::null_mut()
            };
            libc::sendfile(out_fd, in_fd, off_ptr, to_send as size_t)
        });
        if self.timeout.is_some() {
            self.defer_timeout(libc::SO_SNDTIMEO)?;
        }

        if sent < 0 {
            let errno = take_errno();
            let msg = format_errno(errno, "sendfile".to_string());
            return Err(PyOSError::new_err((errno, msg)));
        }
        let offset_up = off_bool.then_some(offset_t);
        Ok((sent as isize, offset_up))
    }

    /// Send -> Sends bytes and returns the number of bytes successfully sent!
    /// This function has 2 arguments (data, flags=0).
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
        Ok(sent as isize)
    }

    /// Recv -> Performs a buffer read and returns the bytes successfully received!
    /// This function has 2 arguments (buffsize=4096, flags=0).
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

    /// Sendto -> Sends bytes and returns the number of bytes successfully sent!
    /// This function has 3 arguments (data, address, flags=0)
    /// The `address` argument can only accept 2 or 4 elements in one tuple!
    /// 2 elements = hostname and port or IP and port on Ipv4!
    /// 4 elements = IP, port, flowinfo, scope_id on IPv6!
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
        Ok(sent as isize)
    }

    /// Recvfrom -> Performs a buffer read and returns the bytes successfully received,
    /// along with (ip, port) in tuple form!
    /// This function has 2 arguments (buffsize=4096, flags=0).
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
