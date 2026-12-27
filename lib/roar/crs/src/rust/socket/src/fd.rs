use crate::r#struct::Socket;
use pyo3::prelude::*;
use libc::c_int;


#[pymethods]
impl Socket {
    pub fn fileno(&self) -> PyResult<c_int> {
        if self.fd < 0 {
            return Err("FD socket is not available in func fileno".to_string());
        }
        Ok(self.fd)
    }
}
