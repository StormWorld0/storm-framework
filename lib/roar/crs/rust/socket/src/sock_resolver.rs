use crate::prelude::*;
use libc::{
    addrinfo, c_char, c_int, freeaddrinfo, gai_strerror, getaddrinfo, inet_ntop, ntohs,
    sockaddr_in, sockaddr_in6, AF_INET, AF_INET6, INET6_ADDRSTRLEN,
};
use pyo3::exceptions::PyOSError;
use pyo3::prelude::*;
use pyo3::types::PyTuple;
use std::ffi::{CStr, CString};
use std::ptr;

#[pyfunction]
#[pyo3(signature = (host=None, serv=None, family=0, socktype=0, protocol=0, flags=0))]
pub fn getaddrinfo(
    py: Python<'_>,
    host: Option<&str>,
    serv: Option<&str>,
    family: c_int,
    stype: c_int,
    proto: c_int,
    flags: c_int,
) -> PyResult<Vec<Py<PyTuple>>> {
    let c_node = match host {
        Some("") | None => None,
        Some(h) => Some(CString::new(h).map_err(|e| PyOSError::new_err(e.to_string()))?),
    };
    let c_service = match serv {
        Some("") | None => None,
        Some(s) => Some(CString::new(s).map_err(|e| PyOSError::new_err(e.to_string()))?),
    };

    let mut hints: addrinfo = unsafe { std::mem::zeroed() };
    hints.ai_family = family;
    hints.ai_socktype = stype;
    hints.ai_protocol = proto;
    hints.ai_flags = flags;

    let mut res: *mut addrinfo = ptr::null_mut();
    let ret = py.detach(move || unsafe {
        getaddrinfo(
            c_node.as_ref().map_or(ptr::null(), |c| c.as_ptr()),
            c_service.as_ref().map_or(ptr::null(), |c| c.as_ptr()),
            &hints, &mut res,
        )
    });

    if ret != 0 {
        let err_str = unsafe {
            let p = gai_strerror(ret);
            if p.is_null() {
                "unknown error".to_string()
            } else {
                CStr::from_ptr(p).to_string_lossy().into_owned()
            }
        };
        return Err(PyOSError::new_err((take_errno(), format!("getaddrinfo failed: {err_str}"))));
    }

    struct AddrInfoGuard(*mut addrinfo);
    impl Drop for AddrInfoGuard {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe { freeaddrinfo(self.0) };
            }
        }
    }
    let _guard = AddrInfoGuard(res);

    enum SockAddrData {
        V4 { ip: String, port: u16 },
        V6 { ip: String, port: u16, flowinfo: u32, scope_id: u32 },
    }

    struct Entry {
        family: i32,
        socktype: i32,
        protocol: i32,
        cname: String,
        sockaddr: SockAddrData,
    }

    let mut entries: Vec<Entry> = Vec::new();
    let mut canon_name = String::new();
    let mut curr = res;

    while !curr.is_null() {
        let info = unsafe { &*curr };

        if canon_name.is_empty() && !info.ai_canonname.is_null() {
            let s = unsafe { CStr::from_ptr(info.ai_canonname) }
                .to_string_lossy()
                .into_owned();
            if !s.is_empty() {
                canon_name = s;
            }
        }

        if info.ai_addr.is_null() {
            curr = info.ai_next;
            continue;
        }

        let mut ip_buf = [0 as c_char; INET6_ADDRSTRLEN as usize];
        let sockaddr_data = match info.ai_family {
            AF_INET => {
                let sin = unsafe { ptr::read_unaligned(info.ai_addr as *const sockaddr_in) };
                let ok = unsafe {
                    inet_ntop(
                        AF_INET, &sin.sin_addr as *const _ as *const _,
                        ip_buf.as_mut_ptr(), ip_buf.len() as _,
                    )
                };
                if ok.is_null() {
                    None
                } else {
                    let ip = unsafe { CStr::from_ptr(ip_buf.as_ptr()) }
                        .to_string_lossy()
                        .into_owned();
                    Some(SockAddrData::V4 {
                        ip, port: unsafe { ntohs(sin.sin_port) },
                    })
                }
            }
            AF_INET6 => {
                let sin6 = unsafe { ptr::read_unaligned(info.ai_addr as *const sockaddr_in6) };
                let ok = unsafe {
                    inet_ntop(
                        AF_INET6, &sin6.sin6_addr as *const _ as *const _,
                        ip_buf.as_mut_ptr(), ip_buf.len() as _,
                    )
                };
                if ok.is_null() {
                    None
                } else {
                    let ip = unsafe { CStr::from_ptr(ip_buf.as_ptr()) }
                        .to_string_lossy()
                        .into_owned();
                    Some(SockAddrData::V6 {
                        ip, port: unsafe { ntohs(sin6.sin6_port) },
                        flowinfo: sin6.sin6_flowinfo, scope_id: sin6.sin6_scope_id,
                    })
                }
            }
            _ => None,
        };

        if let Some(sa) = sockaddr_data {
            entries.push(Entry {
                family: info.ai_family,
                socktype: info.ai_socktype,
                protocol: info.ai_protocol,
                cname: canon_name.clone(),
                sockaddr: sa,
            });
        }
        curr = info.ai_next;
    }

    if entries.is_empty() {
        return Err(PyOSError::new_err("getaddrinfo: No address associated with hostname."));
    }

    entries.sort_by(|a, b| {
        let (ip_a, port_a) = match &a.sockaddr {
            SockAddrData::V4 { ip, port } | SockAddrData::V6 { ip, port, .. } => (ip.as_str(), *port),
        };
        let (ip_b, port_b) = match &b.sockaddr {
            SockAddrData::V4 { ip, port } | SockAddrData::V6 { ip, port, .. } => (ip.as_str(), *port),
        };

        a.socktype
            .cmp(&b.socktype)
            .then_with(|| a.family.cmp(&b.family))
            .then_with(|| ip_a.cmp(ip_b))
            .then_with(|| port_a.cmp(&port_b))
    });

    let mut out = Vec::with_capacity(entries.len());
    for e in entries {
        let sockaddr_tuple = match e.sockaddr {
            SockAddrData::V4 { ip, port } => PyTuple::new(
                py,
                &[
                    ip.into_pyobject(py)?.into_any(),
                    port.into_pyobject(py)?.into_any(),
                ],
            )?,
            SockAddrData::V6 {
                ip,
                port,
                flowinfo,
                scope_id,
            } => PyTuple::new(
                py,
                &[
                    ip.into_pyobject(py)?.into_any(),
                    port.into_pyobject(py)?.into_any(),
                    flowinfo.into_pyobject(py)?.into_any(),
                    scope_id.into_pyobject(py)?.into_any(),
                ],
            )?,
        };
        let row = PyTuple::new(
            py,
            &[
                e.family.into_pyobject(py)?.into_any(),
                e.socktype.into_pyobject(py)?.into_any(),
                e.protocol.into_pyobject(py)?.into_any(),
                e.cname.into_pyobject(py)?.into_any(),
                sockaddr_tuple.into_any(),
            ],
        )?;
        out.push(row.unbind());
    }
    Ok(out)
}
