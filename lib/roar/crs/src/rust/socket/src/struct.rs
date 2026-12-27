use pyo3::prelude::*;
use libc::c_int;

#[pyclass(unsendable)]
struct Socket {
    fd: c_int,
    host: String,
    port: u16,
}
