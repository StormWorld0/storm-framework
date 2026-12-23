use pyo3::prelude::*;

#[pyclass(unsendable)]
struct socket {
    fd: c_int,
}
