use crate::prelude::*;
use std::mem::size_of;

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

    /// Nsectotimeval -> Creates a POSIX timeval structure for use in the setsockopttimeval function.
    /// The implemented time format is ms example: float 0.1 = 0.1ms!
    #[pyo3(signature = (nsec=None))]
    pub fn nsectotimeval(&self, nsec: Option<f64>) -> (time_t, suseconds_t) {
        let nsec = nsec.map(|s| s * 1_000_000_000.0);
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

        (sec as time_t, usec as suseconds_t)
    }

    /// Setsockopttimeval -> Change the timeout limit on the socket descriptor file.
    /// This function has 2 arguments (opt, tv)!
    /// `opt` = Can be filled with SO_SNDTIMEO or SO_RCVTIMEO!
    /// `tv` = Can accept timeval structure from the result of nsectotimeval function!
    #[pyo3(signature = (opt, tv))]
    pub fn setsockopttimeval(&self, opt: u32, tv: (time_t, suseconds_t)) -> PyResult<()> {
        if self.fd < 0 {
            let msgs = format_errno(EBADF, "setsockopttimeval".to_string());
            return Err(PyOSError::new_err((EBADF, msgs)));
        }

        let tvl = timeval {
            tv_sec: tv.0,
            tv_usec: tv.1,
        };
        
        let optname = opt as c_int;
        let optlen = size_of::<timeval>() as socklen_t;

        if optname != SO_SNDTIMEO && optname != SO_RCVTIMEO {
            return Err(PyValueError::new_err("opt value not supported"));
        }

        let rc = unsafe {
            libc::setsockopt(self.fd, SOL_SOCKET, optname,
                             &tvl as *const timeval as *const c_void, optlen)
        };
        
        if rc < 0 {
            let errno = take_errno();
            let msgs = format_errno(errno, "setsockopttimeval".to_string());
            return Err(PyOSError::new_err((errno, msgs)));
        }
        Ok(())
    }
}

impl Socket {
    pub fn setlimit_timeout(&self, opt: c_int) -> PyResult<()> {
        let val = self.nsectotimeval(self.timeout);
        self.setsockopttimeval(opt as u32, val)
    }

    pub fn defer_timeout(&self, opt: c_int) -> PyResult<()> {
        let val = self.nsectotimeval(Some(0.0));
        self.setsockopttimeval(opt as u32, val)
    }
}
