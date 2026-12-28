use crate::prelude::*;
use std::mem::size_of;
use libc::{
    c_int, c_void, socklen_t, SOL_SOCKET,
    SO_RCVTIMEO, SO_SNDTIMEO, timeval, suseconds_t, time_t,
};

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(isize)]
pub enum SocketTimeoutOpt {
    Recv = SO_RCVTIMEO as isize,
    Send = SO_SNDTIMEO as isize,
}

impl TryFrom<c_int> for SocketTimeoutOpt {
    type Error = c_int;
    fn try_from(value: c_int) -> Result<Self, Self::Error> {
        match value {
            x if x == SO_RCVTIMEO => Ok(Self::Recv),
            x if x == SO_SNDTIMEO => Ok(Self::Send),
            other => Err(other),
        }
    }
}

impl Socket {
    fn nsec_to_timeval(&self, nsec: Option<f64>) -> timeval {
        let vsec: i64 = match nsec {
            Some(v) if v.is_finite() => {
                let clamped = v.clamp(i64::MIN as f64, i64::MAX as f64);
                clamped as i64
            }
            _ => 0,
        };

        let vsec = vsec.saturating_add(999);
        let mut sec = vsec.div_euclid(1_000_000_000);
        let mut usec = vsec.rem_euclid(1_000_000_000) / 1_000;
        if usec >= 1_000_000 {
            usec -= 1_000_000;
            sec += 1;
        }

        timeval {
            tv_sec: sec as time_t,
            tv_usec: usec as suseconds_t,
        }
    }

    fn setsockopt_timeval(&self, fd: c_int, opt: SocketTimeoutOpt, tv: timeval) -> PyResult<()> {
        let optname = opt as c_int;
        let optlen = size_of::<timeval>() as socklen_t;

        let rc = unsafe {
            libc::setsockopt(
                fd,
                SOL_SOCKET,
                optname,
                &tv as *const timeval as *const c_void,
                optlen,
            )
        };

        if rc != 0 {
            return Err(PyOSError::new_err((take_errno(), "setsockopt_timeval failed")));
        }
        Ok(())
    }

    pub fn setlimit_timeout(&self, opt: SocketTimeoutOpt) -> PyResult<()> {
        let val = self.nsec_to_timeval(self.timeout);
        self.setsockopt_timeval(self.fd, opt, val)
    }

    pub fn defer_timeout(&self, opt: SocketTimeoutOpt) -> PyResult<()> {
        let val = self.nsec_to_timeval(Some(0.0));
        self.setsockopt_timeval(self.fd, opt, val)
    }
}
