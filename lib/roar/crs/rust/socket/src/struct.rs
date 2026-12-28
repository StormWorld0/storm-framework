use pyo3::prelude::*;

#[pyclass(subclass, module = "rustnet", name = "socket")]
pub struct Socket {
    pub(crate) fd: libc::c_int,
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
