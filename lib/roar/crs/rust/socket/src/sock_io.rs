use crate::prelude::*;
use core::ptr::NonNull;
use core::mem::{size_of, zeroed};
use std::{mem, ptr};

struct SendPtr(*const c_void);
unsafe impl Send for SendPtr {}

#[pymethods]
impl Socket {
    /// Sendall -> Loops bytes until the end and returns the number of successfully sent bytes.
    /// This function has 2 arguments (data, flags=0).
    #[pyo3(signature = (data, flags=0))]
    pub fn sendall(&self, _py: Python<'_>, data: &[u8], flags: u32) -> PyResult<isize> {
        if self.fd < 0 {
            let msgs = format_errno(EBADF, "sendall".to_string());
            return Err(PyOSError::new_err((EBADF, msgs)));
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
            self.setlimit_timeout(SO_SNDTIMEO)?;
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
            self.defer_timeout(SO_SNDTIMEO)?;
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
            let msgs = format_errno(EBADF, "sendfileall".to_string());
            return Err(PyOSError::new_err((EBADF, msgs)));
        }
        let out_fd = self.fd;
        let in_fd = extract_fd(file)?;

        if self.timeout.is_some() {
            self.setlimit_timeout(SO_SNDTIMEO)?;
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
            self.defer_timeout(SO_SNDTIMEO)?;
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
            let msgs = format_errno(EBADF, "sendfile".to_string());
            return Err(PyOSError::new_err((EBADF, msgs)));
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
            self.setlimit_timeout(SO_SNDTIMEO)?;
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
            self.defer_timeout(SO_SNDTIMEO)?;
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
            let msgs = format_errno(EBADF, "send".to_string());
            return Err(PyOSError::new_err((EBADF, msgs)));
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
            self.setlimit_timeout(SO_SNDTIMEO)?;
        }
        let sent = _py.detach(move || unsafe {
            libc::send(fd, data_ptr as *const c_void, len, flags as c_int)
        });
        if self.timeout.is_some() {
            self.defer_timeout(SO_SNDTIMEO)?;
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
            let msgs = format_errno(EBADF, "recv".to_string());
            return Err(PyOSError::new_err((EBADF, msgs)));
        }
        
        if bufsize == 0 {
            return Ok(PyBytes::new(_py, &[]).unbind());
        }

        let fd = self.fd;
        let len = bufsize;

        if self.timeout.is_some() {
            self.setlimit_timeout(SO_RCVTIMEO)?;
        }
        let (n, buf) = _py.detach(move || unsafe {
            let mut buf = vec![0u8; len];
            let n = libc::recv(fd, buf.as_mut_ptr() as *mut c_void, 
                               len as size_t, flags as c_int);
            (n, buf)
        });
        if self.timeout.is_some() {
            self.defer_timeout(SO_RCVTIMEO)?;
        }

        if n < 0 {
            let errno = take_errno();
            let msg = format_errno(errno, "recv".to_string());
            return Err(PyOSError::new_err((errno, msg)));
        }
        
        let n = n as usize;
        Ok(PyBytes::new(_py, &buf[..n]).unbind())
    }

    #[pyo3(signature = (buffer, ancdata=None, address=None, flags=0))]
    pub fn sendmsg(
        &self,
        _py: Python<'_>,
        buffer: Vec<Vec<u8>>,
        ancdata: Option<&Bound<'_, PyAny>>,
        address: Option<&Bound<'_, PyTuple>>,
        flags: u32,
    ) -> PyResult<isize> {
        if self.fd < 0 {
            let msgs = format_errno(EBADF, "sendmsg".to_string());
            return Err(PyOSError::new_err((EBADF, msgs)));
        }

        let addr: Option<SockAddr> = match address {
            Some(tup) => {
                let (host, port, flow, scope) = parse_args(_py, tup, self)?;
                let sock_addr = SockAddr::parse_v46(&host, port, flow, scope)
                    .map_err(|errno| PyOSError::new_err((errno, "invalid socket address")))?;
                Some(sock_addr)
            }
            None => None,   
        };
        let (addr_ptr, addr_len): (*mut c_void, socklen_t) = match addr.as_ref() {
            Some(sa) => {
                let (ptr, len) = sa.as_ptr_len();
                (ptr as *mut c_void, len)
            }
            None => (ptr::null_mut(), 0),
        };

        let mut iovs: Vec<iovec> = buffer
            .iter()
            .map(|b| iovec {
                iov_base: b.as_ptr() as *mut c_void,
                iov_len: b.len(),
            })
            .collect();

        let mut ctrl = pack_ancdata(_py, ancdata)?;
        let (ctrl_ptr, ctrl_len) = match ctrl.as_mut() {
            Some(b) => {
                let (p, l) = b.as_mut_ptr_and_len();
                (p, l as _)
            }
            None => (ptr::null_mut(), 0),
        };
        let mut msg: msghdr = unsafe { mem::zeroed() };
        msg.msg_name = addr_ptr as *mut c_void;
        msg.msg_namelen = addr_len;
        msg.msg_iov = if iovs.is_empty() {
            ptr::null_mut()
        } else {
            iovs.as_mut_ptr()
        };
        msg.msg_iovlen = iovs.len() as _;
        msg.msg_control = ctrl_ptr;
        msg.msg_controllen = ctrl_len;
        msg.msg_flags = 0;

        struct MsgAddr(usize);
        unsafe impl Send for MsgAddr {}
        unsafe impl Sync for MsgAddr {}

        if self.timeout.is_some() {
            self.setlimit_timeout(SO_SNDTIMEO)?;
        }
        let msg_addr = MsgAddr((&mut msg as *mut msghdr) as usize);
        let fd = self.fd;
        let sent = _py.detach(move || unsafe {
            let msg_ref = &mut *(msg_addr.0 as *mut msghdr);
            sendmsg(fd, msg_ref, flags as c_int)
        });
        if self.timeout.is_some() {
            self.defer_timeout(SO_SNDTIMEO)?;
        }

        if sent < 0 {
            let errno = take_errno();
            let msgs = format_errno(errno, "sendmsg".to_string());
            return Err(PyOSError::new_err((errno, msgs)));
        }
        Ok(sent as isize)
    }

    #[pyo3(signature = (bufsize, ancbufsize=0, flags=0))]
    pub fn recvmsg(
        &self,
        _py: Python<'_>,
        bufsize: usize,
        ancbufsize: usize,
        flags: u32,
    ) -> PyResult<(Py<PyBytes>, Py<PyList>, c_int, Option<Py<PyTuple>>)> {
        if self.fd < 0 {
            let msgs = format_errno(EBADF, "recvmsg".to_string());
            return Err(PyOSError::new_err((EBADF, msgs)));
        }

        let mut data_buf = vec![0u8; bufsize];
        let mut iov = iovec {
            iov_base: if data_buf.is_empty() {
                ptr::null_mut()
            } else {
                data_buf.as_mut_ptr().cast::<c_void>()
            },
            iov_len: data_buf.len(),
        };

        let mut addr_storage: sockaddr_storage = unsafe { mem::zeroed() };
        let mut ctrl = if ancbufsize > 0 {
            Some(AlignedControlBuf::zeroed(ancbufsize))
        } else {
            None
        };

        let (ctrl_ptr, ctrl_len) = match ctrl.as_mut() {
            Some(buf) => {
                let (p, l) = buf.as_mut_ptr_and_len();
                (p, l as _)
            }
            None => (ptr::null_mut(), 0),
        };

        let mut msg: msghdr = unsafe { mem::zeroed() };
        msg.msg_name = (&mut addr_storage as *mut sockaddr_storage).cast::<c_void>();
        msg.msg_namelen = size_of::<sockaddr_storage>() as socklen_t;
        msg.msg_iov = &mut iov;
        msg.msg_iovlen = 1;
        msg.msg_control = ctrl_ptr;
        msg.msg_controllen = ctrl_len;
        msg.msg_flags = 0;

        struct MsgAddr(usize);
        unsafe impl Send for MsgAddr {}
        unsafe impl Sync for MsgAddr {}

        if self.timeout.is_some() {
            self.setlimit_timeout(SO_RCVTIMEO)?;
        }
        let msg_addr = MsgAddr((&mut msg as *mut msghdr) as usize);
        let fd = self.fd;
        let n = _py.detach(move || unsafe {
            let msg_ref = &mut *(msg_addr.0 as *mut msghdr);
            recvmsg(fd, msg_ref, flags as c_int) 
        });
        if self.timeout.is_some() {
            self.defer_timeout(SO_RCVTIMEO)?;
        }
        
        if n < 0 {
            let errno = take_errno();
            let msgs = format_errno(errno, "recvmsg".to_string());
            return Err(PyOSError::new_err((errno, msgs)));
        }

        let read_len = (n as usize).min(data_buf.len());
        let data_py = PyBytes::new(_py, &data_buf[..read_len]).unbind();

        let addr_py: Option<Py<PyTuple>> = if msg.msg_namelen > 0 {
            let (ip, port) = parse_sockaddr(&addr_storage, msg.msg_namelen)?;
            let tup = match addr_storage.ss_family as c_int {
                AF_INET6 => {
                    let ipv6 = unsafe {
                        ptr::read_unaligned(&addr_storage as *const _ as *const sockaddr_in6)
                    };
                    PyTuple::new(
                        _py,
                        &[
                            ip.into_pyobject(_py)?.into_any(),
                            port.into_pyobject(_py)?.into_any(),
                            ipv6.sin6_flowinfo.into_pyobject(_py)?.into_any(),
                            ipv6.sin6_scope_id.into_pyobject(_py)?.into_any(),
                        ],
                    )?
                }
                _ => PyTuple::new(
                    _py,
                    &[
                        ip.into_pyobject(_py)?.into_any(),
                        port.into_pyobject(_py)?.into_any(),
                    ],
                )?,
            };
            Some(tup.unbind())
        } else {
            None
        };
        let ancdata_py = unpack_ancdata(_py, &msg)?;
        
        Ok((data_py, ancdata_py, msg.msg_flags, addr_py))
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
            let msgs = format_errno(EBADF, "sendto".to_string());
            return Err(PyOSError::new_err((EBADF, msgs)));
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
            self.setlimit_timeout(SO_SNDTIMEO)?;
        }
        let sent = _py.detach(move || unsafe {
            libc::sendto(fd, data_ptr as *const c_void, len, flags as c_int, 
                         addr_bits as *const sockaddr, addr_len)
        });
        if self.timeout.is_some() {
            self.defer_timeout(SO_SNDTIMEO)?;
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
            let msgs = format_errno(EBADF, "recvfrom".to_string());
            return Err(PyOSError::new_err((EBADF, msgs)));
        }

        let fd = self.fd;
        let len = bufsize;

        if self.timeout.is_some() {
            self.setlimit_timeout(SO_RCVTIMEO)?;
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
            self.defer_timeout(SO_RCVTIMEO)?;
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
