use crate::prelude::*;

#[pymethods]
impl Socket {
    #[pyo3(signature = (level, name, value=0))]
    pub fn setsockopt(&self, level: i32, name: i32, value: u32) -> PyResult<()> {
        if self.fd < 0 {
            let msgs = format_errno(EBADF, "setsockopt".to_string());
            return Err(PyOSError::new_err((EBADF, msgs)));
        }

        let value: c_int = value as i32;
        let rc = unsafe {
            libc::setsockopt(self.fd, level as c_int, name as c_int, 
                             &value as *const c_int as *const c_void, size_of::<c_int>() as socklen_t)
        };

        if rc < 0 {
            let errno = take_errno();
            let msg = format_errno(errno, "setsockopt".to_string());
            return Err(PyOSError::new_err((errno, msg)));
        }
        Ok(())
    }

    pub fn getsockopt(&self, level: i32, name: i32) -> PyResult<c_int> {
        if self.fd < 0 {
            let msgs = format_errno(EBADF, "getsockopt".to_string());
            return Err(PyOSError::new_err((EBADF, msgs)));
        }

        let mut value: c_int = 0;
        let mut len = std::mem::size_of::<libc::c_int>() as socklen_t;
        
        let rc = unsafe {
            libc::getsockopt(self.fd, level as c_int, name as c_int,
                             &mut value as *mut c_int as *mut c_void, &mut len)
        };

        if rc < 0 {
            let errno = take_errno();
            let msg = format_errno(errno, "getsockopt".to_string());
            return Err(PyOSError::new_err((errno, msg)));
        }
        Ok(value)
    }

    #[pyo3(signature = (value=None))]
    pub fn settimeout(&mut self, value: Option<f64>) -> PyResult<()> {
        self.timeout = value;
        Ok(())
    }

    pub fn gettimeout(&self) -> Option<f64> {
        self.timeout
    }
}
