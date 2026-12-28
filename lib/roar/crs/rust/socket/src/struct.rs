use pyo3::prelude::*;
use libc::c_int;

#[pyclass(subclass, module = "rustnet", name = "socket")]
pub struct Socket {
    pub(crate) fd: c_int,
    
    #[pyo3(get)]
    pub(crate) family: c_int,
    pub(crate) stype: c_int,
    pub(crate) proto: c_int,
}

impl Drop for Socket {
    fn drop(&mut self) {
        if self.fd >= 0 {
            unsafe {
                libc::close(self.fd);
            }
            self.fd = -1;
        }
    }
}

#[pymethods]
impl Socket {
    #[getter(name = "type")]
    pub fn get_type(&self) -> PyResult<c_int> {
        self.stype
    }
}
