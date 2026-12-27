use crate::r#struct::Socket;
use crate::parse::SockAddr;
use crate::errors::take_errno;
use pyo3::prelude::*;
use pyo3::exceptions::PyOSError;
use libc::c_int;
use std::ptr::null_mut;


#[pymethods]
impl Socket {
    #[new]
    pub fn new(family: i32, stype: i32, proto: i32) -> PyResult<Self> {
        let fd = unsafe {
            libc::socket(family as c_int, stype as c_int, proto as c_int)
        };
        if fd < 0 {
            return Err(PyOSError::new_err((take_errno(), ""));
        }
        Ok(Self { fd })
    }

    pub fn bind(
        &mut self,
        host: &str,
        port: u16,
        flowinfo: u32,
        scope_id: u32,
    ) -> PyResult<()> {
        if self.fd < 0 {
            return Err("FD socket is not available in func bind".to_string());
        }
        
        let sa = match SockAddr::parse(host, &port, flowinfo, scope_id) {
            Ok(v) => v,
            Err(errno) => return Err(PyOSError::new_err((errno, "SockAddr parse failed")));,
        };
        
        let (ptr, len) = sa.as_ptr_len();
        let rc = unsafe {
            libc::bind(self.fd, ptr, len)
        };
        
        if rc < 0 {
            return Err(PyOSError::new_err((take_errno(), "bind failed"));
        }
        self.host = host.to_string();
        self.port = port;
        Ok(())
    }

    pub fn listen(&self, backlog: i32) -> PyResult<()> {
        if self.fd < 0 {
            return Err("FD socket is not available in func listen".to_string());
        }
        
        let rc = unsafe {
            libc::listen(self.fd, backlog as c_int)
        };
        
        if rc < 0 {
            Err(PyOSError::new_err((take_errno(), "listen failed"))
        } else {
            Ok(())
        }
    }

    pub fn accept(&self, flags: i32) -> PyResult<> {
        if self.fd < 0 {
            return Err("FD socket is not available in func accept".to_string());
        }

        let sa = match SockAddr::parse(self.host, self.port) {
            Ok(v) => v,
            Err(errno) => return Err(PyOSError::new_err((errno, "SockAddr parse failed")));,
        };
        let (ptr, len) = sa.as_ptr_len();
        
        let cfd = unsafe {
            libc::accept4(self.fd, null_mut(), null_mut(), flags as c_int)
        };

        if cfd < 0 {
            return Err(PyOSError::new_err((take_errno(), "accept failed")));
        }
        Ok(cfd)
    }

    pub fn close(&mut self) -> PyResult<()> {
        if self.fd < 0 {
            return Err("FD socket is not available in func close".to_string());
        }
        
        let rc = unsafe {
            libc::close(self.fd)
        };
        
        self.fd = -1;
        if rc < 0 { 
            return Err(PyOSError::new_err((take_errno(), "close failed"));
        }
        Ok(())
    }
}
