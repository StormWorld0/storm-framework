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
            return Err(PyOSError::new_err((take_errno(), "socket failed"));
        }
        Ok(Self { fd })
    }

    pub fn bind(&self, host: &str, port: u16) -> PyResult<()> {
        if self.fd < 0 {
            return Err(PyOSError::new_err("FD socket is not available in func bind"));
        }
        
        let sa = match SockAddr::parse(host, port) {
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
        Ok(())
    }

    pub fn listen(&self, backlog: i32) -> PyResult<()> {
        if self.fd < 0 {
            return Err(PyOSError::new_err("FD socket is not available in func listen"));
        }
        
        let rc = unsafe {
            libc::listen(self.fd, backlog as c_int)
        };
        
        if rc < 0 {
            return Err(PyOSError::new_err((take_errno(), "listen failed"));
        }
        Ok(())
    }

    pub fn accept(&self, _py: Python<'_>) -> PyResult<c_int> {
        if self.fd < 0 {
            return Err(PyOSError::new_err("FD socket is not available in func accept"));
        }

        let fd = self.fd
        let result =  _py.detach(move || {
            let cfd = unsafe {
                libc::accept(fd, null_mut(), null_mut())
            };

            if cfd < 0 {
                Err(take_errno())
            } else {
                Ok(cfd)
            }
        });

        result.map_err(|errno| {
            PyOSError::new_err((errno, "accept failed"))
        })
    }

    pub fn connect(&self, _py: Python<'_>, host: &str, port: u16) -> PyResult<()> {
        if self.fd < 0 {
            return Err(PyOSError::new_err("FD socket is not available in func connect"));
        }

        let sa = match SockAddr::parse(host, port) {
            Ok(v) => v,
            Err(errno) => return Err(PyOSError::new_err((errno, "SockAddr parse failed")));,
        };

        let fd = self.fd
        let result = _py.detach(move || {
            let (ptr, len) = sa.as_ptr_len();
            
            let rc = unsafe {
                libc::connect(fd, ptr, len)
            };

            if rc < 0 {
                Err(take_errno())
            } else {
                Ok(())
            }
        });
        
        result.map_err(|errno| {
            PyOSError::new_err((errno, "connect failed"))
        })
    }

    pub fn shutdown(&self, how: i32) -> PyResult<()> {
        if self.fd < 0 {
            return Err(PyOSError::new_err("FD socket is not available in func shutdown"));
        }

        let rc = unsafe {
            libc::shutdown(self.fd, how as c_int)
        };

        if rc < 0 { 
            return Err(PyOSError::new_err((take_errno(), "shutdown failed"));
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
            return Err(PyOSError::new_err((take_errno(), "close failed"));
        }
        Ok(())
    }
}
