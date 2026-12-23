use pyo3::prelude::*;
use pyo3::exceptions::{PyTypeError, PyValueError, PyOSError, PyRuntimeError}; 
use std::fmt;

#[derive(Debug)]
pub enum PyError {
    TypeError(String),
    ValueError(String),
    IOError(std::io::Error),
    PythonError(PyErr),
}

impl fmt::Display for PyError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            PyError::TypeError(msg) => write!(f, "Type Error: {}", msg),
            PyError::ValueError(msg) => write!(f, "Value Error: {}", msg),
            PyError::IOError(err) => write!(f, "I/O System Error: {}", err),
            PyError::PythonError(err) => write!(f, "Python Internal Error: {}", err),
        }
    }
}

impl std::error::Error for PyError {
    // Provides access to the root cause of the error if required by the debugger.
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            PyError::IOError(err) => Some(err),
            PyError::PythonError(err) => Some(err),
            _ => None,
        }
    }
}

// Automatic conversion implementation of std::io::Error
impl From<std::io::Error> for PyError {
    fn from(err: std::io::Error) -> Self {
        PyError::IOError(err)
    }
}

// Automatic conversion implementation of PyErr (for PyO3)
impl From<PyErr> for PyError {
    fn from(err: PyErr) -> Self {
        PyError::PythonError(err)
    }
}

// Crucial Part: Converting back to Python Exception
impl std::convert::From<PyError> for PyErr {
    fn from(err: PyError) -> PyErr {
        match err {
            PyError::TypeError(msg) => PyTypeError::new_err(msg),
            PyError::ValueError(msg) => PyValueError::new_err(msg),
            // Converts std::io::Error directly to an accurate PyOSError
            PyError::IOError(err) => PyOSError::new_err(err.to_string()),
            PyError::PythonError(err) => err,
        }
    }
}

pub type ErrResult<T> = Result<T, PyError>;
