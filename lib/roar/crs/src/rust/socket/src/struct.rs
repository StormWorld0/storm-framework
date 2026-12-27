use pyo3::prelude::*;
use libc::c_int;

#[pyclass(name = "socket")]
pub struct Socket {
    fd: c_int,
}
