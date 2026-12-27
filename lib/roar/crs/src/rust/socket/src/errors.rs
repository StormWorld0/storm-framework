use pyo3::exceptions::{
    PyBlockingIOError, PyConnectionRefusedError, PyInterruptedError, PyOSError, PyTimeoutError,
    PyTypeError, PyValueError,
};
use pyo3::prelude::*;
use std::fmt;
use std::io::ErrorKind;

#[derive(Debug)]
pub enum PyError {
    TypeError(String),
    ValueError(String),
    IOError(std::io::Error),
    PythonError(PyErr),
    OSError(String),
    BlockingIOError(String),
    TimeoutError(String),
    InterruptedError(String),
    ConnectionRefusedError(String),
}

impl fmt::Display for PyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PyError::TypeError(msg) => write!(f, "Type Error: {}", msg),
            PyError::ValueError(msg) => write!(f, "Value Error: {}", msg),
            PyError::IOError(err) => write!(f, "I/O System Error: {}", err),
            PyError::PythonError(err) => write!(f, "Python Internal Error: {}", err),
            PyError::BlockingIOError(msg) => write!(f, "{}", msg),
            PyError::TimeoutError(msg) => write!(f, "{}", msg),
            PyError::OSError(msg) => write!(f, "{}", msg),
            PyError::InterruptedError(msg) => write!(f, "{}", msg),
            PyError::ConnectionRefusedError(msg) => write!(f, "{}", msg),
        }
    }
}

impl std::error::Error for PyError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            PyError::IOError(err) => Some(err),
            _ => None,
        }
    }
}

impl From<std::io::Error> for PyError {
    fn from(err: std::io::Error) -> Self {
        PyError::IOError(err)
    }
}

impl From<PyErr> for PyError {
    fn from(err: PyErr) -> Self {
        PyError::PythonError(err)
    }
}

impl From<PyError> for PyErr {
    fn from(err: PyError) -> PyErr {
        match err {
            PyError::TypeError(msg) => PyTypeError::new_err(msg),
            PyError::ValueError(msg) => PyValueError::new_err(msg),
            PyError::OSError(msg) => PyOSError::new_err(msg),
            PyError::BlockingIOError(msg) => PyBlockingIOError::new_err(msg),
            PyError::TimeoutError(msg) => PyTimeoutError::new_err(msg),
            PyError::InterruptedError(msg) => PyInterruptedError::new_err(msg),
            PyError::ConnectionRefusedError(msg) => PyConnectionRefusedError::new_err(msg),
            PyError::PythonError(err) => err,
            PyError::IOError(err) => match err.kind() {
                ErrorKind::TimedOut => PyTimeoutError::new_err(err.to_string()),
                ErrorKind::Interrupted => PyInterruptedError::new_err(err.to_string()),
                ErrorKind::ConnectionRefused => PyConnectionRefusedError::new_err(err.to_string()),
                ErrorKind::WouldBlock => PyBlockingIOError::new_err(err.to_string()),
                _ => PyErr::from(err),
            },
        }
    }
}

pub type FinalResult<T> = Result<T, PyError>;

