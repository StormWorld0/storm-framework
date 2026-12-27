use pyo3::prelude::*;

#[pyclass(unsendable)]
struct Socket {
    fd: c_int,
}
