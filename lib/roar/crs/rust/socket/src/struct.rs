use pyo3::prelude::*;
use libc::c_int;

#[pyclass(subclass, module = "rustnet", name = "socket")]
pub struct Socket {
    pub(crate) fd: c_int,
    #[pyo3(get)]
    pub(crate) family: c_int,
    pub(crate) stype: c_int,
    #[pyo3(get)]
    pub(crate) proto: c_int,
    pub(crate) timeout: Option<f64>,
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
    #[getter(r#type)]
    pub fn r#type(&self) -> c_int {
        self.stype
    }
}
