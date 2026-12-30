use libc::c_int;
use pyo3::exceptions::{PyOSError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::PyAny;

fn extract_fd(obj: &Bound<'_, PyAny>) -> PyResult<c_int> {
    // Try taking FD
    if let Ok(fd) = obj.extract::<c_int>() {
        if fd < 0 {
            return Err(PyValueError::new_err("file descriptor must be non-negative"));
        }
        return Ok(fd);
    }

    // Fallback to file-like objects via .fileno()
    let fileno_obj = obj.call_method0("fileno")?;
    let fd: c_int = fileno_obj.extract()?;
    if fd < 0 {
        return Err(PyValueError::new_err("fileno() returned a negative descriptor"));
    }
    Ok(fd)
}
