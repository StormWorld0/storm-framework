use crate::prelude::*;
use pyo3::prelude::*;
use std::mem::size_of;
use libc::{c_int, c_void, socklen_t};

#[pymethods]
impl Socket {
    #[pyo3(signature = (level, name, value=0))]
    pub fn setsockopt(&self, level: u32, name: u32, value: u32) -> PyResult<()> {
        if self.fd < 0 {
            return Err(PyOSError::new_err("FD socket is not available in func setsockopt"));
        }

        let value: c_int = value as i32;
        let rc = unsafe {
            libc::setsockopt(self.fd, level as c_int, name as c_int, 
                             &value as *const c_int as *const c_void, size_of::<c_int>() as socklen_t)
        };

        if rc < 0 {
            return Err(PyOSError::new_err((take_errno(), "setsockopt failed")));
        }
        Ok(())
    }

    pub fn getsockopt(&self, level: u32, name: u32) -> PyResult<c_int> {
        if self.fd < 0 {
            return Err(PyOSError::new_err("FD socket is not available in func getsockopt"));
        }

        let mut value: c_int = 0;
        let mut len = std::mem::size_of::<libc::c_int>() as libc::socklen_t;
        
        let rc = unsafe {
            libc::getsockopt(self.fd, level as c_int, name as c_int,
                             &mut value as *mut c_int as *mut c_void, &mut len)
        };

        if rc < 0 {
            return Err(PyOSError::new_err((take_errno(), "getsockopt failed")));
        }
        Ok(value)
    }

    #[pyo3(signature = (value=None))]
    pub fn settimeout(&mut self, value: Option<f64>) -> PyResult<()> {
        self.timeout = value
        Ok(())
    }

    pub fn gettimeout(&self) -> Option<f64> {
        self.timeout
    }
}
