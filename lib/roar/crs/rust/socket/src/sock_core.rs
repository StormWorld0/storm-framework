use crate::prelude::*;
use core::mem::{size_of, zeroed};


#[pymethods]
impl Socket {
    #[new]
    #[pyo3(signature = (family=None, r#type=None, proto=None, fileno=None))]
    pub fn new(family: Option<u32>, r#type: Option<u32>, proto: Option<u32>, fileno: Option<u32>) -> PyResult<Self> {
        let family = family.unwrap_or(0);
        let stype = r#type.unwrap_or(0);
        let proto = proto.unwrap_or(0);
        
        let fd = match fileno {
            Some(fd) => fd as c_int,
            None => unsafe {
                libc::socket(family as c_int, stype as c_int, proto as c_int)
            },
        };
        
        if fd < 0 {
            let errno = take_errno();
            let msg = format_errno(errno, "socket".to_string());
            return Err(PyOSError::new_err((errno, msg)));
        }
        setcloexec(fd)?;
        Ok(Self { 
            fd: fd,
            family: family as c_int,
            stype: stype as c_int,
            proto: proto as c_int,
            timeout: None,
        })
    }

    #[pyo3(signature = (address))]
    pub fn bind(&self, _py: Python<'_>, address: &Bound<'_, PyTuple>) -> PyResult<()> {
        if self.fd < 0 {
            return Err(PyOSError::new_err("FD socket is not available in func bind"));
        }

        let (host, port, flow, scope) = parse_args(_py, address, self)?;
        
        let sa = match SockAddr::parse_v46(host.as_str(), port, flow, scope) {
            Ok(v) => v,
            Err(errno) => return Err(PyOSError::new_err((errno, "SockAddr parse failed"))),
        };
        let (ptr, len) = sa.as_ptr_len();
        
        let rc = unsafe {
            libc::bind(self.fd, ptr, len)
        };
        
        if rc < 0 {
            let errno = take_errno();
            let msg = format_errno(errno, "bind".to_string());
            return Err(PyOSError::new_err((errno, msg)));
        }
        Ok(())
    }

    #[pyo3(signature = (backlog=128))]
    pub fn listen(&self, backlog: u32) -> PyResult<()> {
        if self.fd < 0 {
            return Err(PyOSError::new_err("FD socket is not available in func listen"));
        }

        let rc = unsafe {
            libc::listen(self.fd, backlog as c_int)
        };
        
        if rc < 0 {
            let errno = take_errno();
            let msg = format_errno(errno, "listen".to_string());
            return Err(PyOSError::new_err((errno, msg)));
        }
        Ok(())
    }

    pub fn accept(&self, _py: Python<'_>) -> PyResult<(Py<Self>, (String, u16))> {
        if self.fd < 0 {
            return Err(PyOSError::new_err("FD socket is not available in func accept"));
        }

        let mut storage: sockaddr_storage = unsafe { zeroed() };
        let mut addr_len = size_of::<sockaddr_storage>() as socklen_t;
        let fd = self.fd;
        
        let cfd = _py.detach(move || unsafe {
            libc::accept(
                fd, 
                &mut storage as *mut sockaddr_storage as *mut sockaddr,
                &mut addr_len,
            )
        });
        
        if cfd < 0 {
            let errno = take_errno();
            let msg = format_errno(errno, "accept".to_string());
            return Err(PyOSError::new_err((errno, msg)));
        }

        let _client = match Self::new(None, None, None, Some(cfd as u32)) {
            Ok(sock) => sock,
            Err(e) => {
                unsafe { libc::close(cfd); }
                return Err(e);
            }
        };
        let client_sock = match Py::new(_py, _client) {
            Ok(obj) => obj,
            Err(e) => {
                unsafe { libc::close(cfd); }
                return Err(e);
            }
        };
        let peer_tuple = parse_sockaddr(&storage, addr_len)?;
        setcloexec(cfd)?;
        Ok((client_sock, peer_tuple))
    }

    #[pyo3(signature = (address))]
    pub fn connect(&self, _py: Python<'_>, address: &Bound<'_, PyTuple>) -> PyResult<()> {
        if self.fd < 0 {
            return Err(PyOSError::new_err("FD socket is not available in func connect"));
        }

        let (host, port, flow, scope) = parse_args(_py, address, self)?;

        let sa = match SockAddr::parse_v46(host.as_str(), port, flow, scope) {
            Ok(v) => v,
            Err(errno) => return Err(PyOSError::new_err((errno, "SockAddr parse failed"))),
        };
        let (ptr, len) = sa.as_ptr_len();
        let addr_bits = ptr as usize;
        let fd = self.fd;

        if self.timeout.is_some() {
            self.setlimit_timeout(libc::SO_SNDTIMEO)?;
        }
        let rc = _py.detach(move || unsafe {
            libc::connect(fd, addr_bits as *const sockaddr, len)
        });
        if self.timeout.is_some() {
            self.defer_timeout(libc::SO_SNDTIMEO)?;
        }
        
        if rc < 0 {
            let errno = take_errno();
            let msg = format_errno(errno, "connect".to_string());
            return Err(PyOSError::new_err((errno, msg)));
        }
        Ok(())
    }

    pub fn detach(&mut self) -> PyResult<c_int> {
        if self.fd < 0 {
            return Err(PyOSError::new_err("FD socket is not available in func shutdown"));
        }

        let fd = self.fd;
        self.fd = -1;
        
        Ok(fd)
    }

    pub fn shutdown(&self, how: u32) -> PyResult<()> {
        if self.fd < 0 {
            return Err(PyOSError::new_err("FD socket is not available in func shutdown"));
        }

        let rc = unsafe {
            libc::shutdown(self.fd, how as c_int)
        };

        if rc < 0 { 
            let errno = take_errno();
            let msg = format_errno(errno, "shutdown".to_string());
            return Err(PyOSError::new_err((errno, msg)));
        }
        Ok(())
    }

    pub fn close(&mut self) -> PyResult<()> {
        if self.fd < 0 {
            return Err(PyOSError::new_err("FD socket is not available in func close"));
        }
        
        let rc = unsafe {
            libc::close(self.fd)
        };
        
        self.fd = -1;
        if rc < 0 { 
            let errno = take_errno();
            let msg = format_errno(errno, "close".to_string());
            return Err(PyOSError::new_err((errno, msg)));
        }
        Ok(())
    }
}
