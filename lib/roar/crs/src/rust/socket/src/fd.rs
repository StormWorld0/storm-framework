use crate::prelude::*;
use pyo3::prelude::*;
use libc::c_int;


#[pymethods]
impl Socket {
    pub fn fileno(&self) -> PyResult<c_int> {
        if self.fd < 0 {
            return Err(PyOSError::new_err("FD socket is not available in func fileno"));
        }
        Ok(self.fd)
    }
}
