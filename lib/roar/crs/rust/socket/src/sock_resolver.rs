use crate::prelude::*;
use libc::{
    freeaddrinfo as libc_freeaddrinfo, getaddrinfo as libc_getaddrinfo,
    gai_strerror, getnameinfo as libc_getnameinfo,
};
use std::mem::{size_of, zeroed};
use std::net::{Ipv4Addr, Ipv6Addr};
use std::ffi::{CStr, CString, OsString};
use std::os::unix::ffi::OsStringExt;
use std::ptr;

/// Getaddrinfo -> Translates hostnames and connection information into a list of socket addresses ready to use!
/// This function can return [(family, socktype, protocol, canonname (sockaddr))]
/// It has arguments (host=None, serv=None, family=0, type=0, proto=0, flags=0).
#[pyfunction]
#[pyo3(signature = (host=None, serv=None, family=0, r#type=0, proto=0, flags=0))]
pub fn getaddrinfo(
    py: Python<'_>,
    host: Option<&str>,
    serv: Option<&str>,
    family: u32,
    r#type: u32,
    proto: u32,
    flags: u32,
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
    hints.ai_family = family as c_int;
    hints.ai_socktype = r#type as c_int;
    hints.ai_protocol = proto as c_int;
    hints.ai_flags = flags as c_int;

    let mut res: *mut addrinfo = ptr::null_mut();
    let ret = unsafe {
        libc_getaddrinfo(
            c_node.as_ref().map_or(ptr::null(), |c| c.as_ptr()),
            c_service.as_ref().map_or(ptr::null(), |c| c.as_ptr()),
            &hints, &mut res,
        )
    };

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
                unsafe { libc_freeaddrinfo(self.0) };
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

        let sockaddr_data = match info.ai_family {
            AF_INET => {
                if (info.ai_addrlen as usize) < std::mem::size_of::<sockaddr_in>() {
                    None
                } else {
                    let sin = unsafe { ptr::read_unaligned(info.ai_addr as *const sockaddr_in) };
                    let ip = Ipv4Addr::from(sin.sin_addr.s_addr.to_ne_bytes()).to_string();
                    Some(SockAddrData::V4 { ip, port: ntohs(sin.sin_port) })
                }
            }
            AF_INET6 => {
                if (info.ai_addrlen as usize) < std::mem::size_of::<sockaddr_in6>() {
                    None
                } else {
                    let sin6 = unsafe { ptr::read_unaligned(info.ai_addr as *const sockaddr_in6) };
                    let ip = Ipv6Addr::from(sin6.sin6_addr.s6_addr).to_string();
                    Some(SockAddrData::V6 {
                        ip, port: ntohs(sin6.sin6_port),
                        flowinfo: sin6.sin6_flowinfo,
                        scope_id: sin6.sin6_scope_id,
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
                ip, port, flowinfo, scope_id,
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


struct RawPtr<T>(*mut T);
unsafe impl<T> Send for RawPtr<T> {}

struct ConstPtr<T>(*const T);
unsafe impl<T> Send for ConstPtr<T> {}
unsafe impl<T> Sync for ConstPtr<T> {}

/// Getnameinfo -> Performs a change operation from an address and returns (hostname, service) in tuple form!
/// This function has 2 arguments (address, flags=0)
/// the *address* argument can accept 2 or 4 elements in one tuple!
#[pyfunction]
#[pyo3(signature = (address, flags=0))]
pub fn getnameinfo(
    _py: Python<'_>,
    address: &Bound<'_, PyTuple>,
    flags: u32,
) -> PyResult<(String, String)> {
    let (host, port, flowinfo, scope_id) = parse_args_2(address)?;

    let mut storage: sockaddr_storage = unsafe { zeroed() };
    let salen: socklen_t;

    if let Ok(v4) = host.as_str().parse::<Ipv4Addr>() {
        let sin = sockaddr_in {
            #[cfg(any(
                target_os = "macos",
                target_os = "ios",
                target_os = "freebsd",
                target_os = "openbsd",
                target_os = "netbsd"
            ))]
            sin_len: size_of::<sockaddr_in>() as u8,
            sin_family: AF_INET as sa_family_t,
            sin_port: port.to_be(),
            sin_addr: in_addr {
                s_addr: u32::from(v4).to_be(),
            },
            sin_zero: [0; 8],
        };
        unsafe {
            ptr::write_unaligned(&mut storage as *mut _ as *mut sockaddr_in, sin);
        }
        salen = size_of::<sockaddr_in>() as socklen_t;
    } else if let Ok(v6) = host.as_str().parse::<Ipv6Addr>() {
        let sin6 = sockaddr_in6 {
            #[cfg(any(
                target_os = "macos",
                target_os = "ios",
                target_os = "freebsd",
                target_os = "openbsd",
                target_os = "netbsd"
            ))]
            sin6_len: size_of::<sockaddr_in6>() as u8,
            sin6_family: AF_INET6 as sa_family_t,
            sin6_port: port.to_be(),
            sin6_flowinfo: flowinfo,
            sin6_addr: in6_addr {
                s6_addr: v6.octets(),
            },
            sin6_scope_id: scope_id,
        };
        unsafe {
            ptr::write_unaligned(&mut storage as *mut _ as *mut sockaddr_in6, sin6);
        }
        salen = size_of::<sockaddr_in6>() as socklen_t;
    } else {
        return Err(PyValueError::new_err("Invalid address format."));
    }

    let mut host_buf = [0 as c_char; NI_MAXHOST as usize];
    let mut serv_buf = [0 as c_char; NI_MAXSERV as usize];

    #[cfg(target_os = "android")]
    type NameInfoLen = usize;
    #[cfg(not(target_os = "android"))]
    type NameInfoLen = socklen_t;
    
    let sa_ptr = ConstPtr(&storage as *const _ as *const sockaddr);
    let host_ptr = RawPtr(host_buf.as_mut_ptr());
    let serv_ptr = RawPtr(serv_buf.as_mut_ptr());
    let host_len: NameInfoLen = host_buf.len();
    let serv_len: NameInfoLen = serv_buf.len();

    let ret = unsafe {
        libc_getnameinfo(
            sa_ptr.0, salen, host_ptr.0, host_len,
            serv_ptr.0, serv_len, flags as c_int,
        )
    };

    if ret != 0 {
        let err_str = unsafe {
            let p = gai_strerror(ret);
            if p.is_null() {
                "unknown error".to_string()
            } else {
                CStr::from_ptr(p).to_string_lossy().into_owned()
            }
        };
        return Err(PyOSError::new_err((take_errno(), format!("getnameinfo failed: {err_str}"))));
    }

    let host_out = unsafe { CStr::from_ptr(host_buf.as_ptr()) }
        .to_string_lossy()
        .into_owned();
    let serv_out = unsafe { CStr::from_ptr(serv_buf.as_ptr()) }
        .to_string_lossy()
        .into_owned();
    Ok((host_out, serv_out))
}

/// Gethostname -> Gets the hostname of the local network and returns it as a string!
#[pyfunction]
pub fn gethostname() -> PyResult<String> {
    let mut buf = vec![0u8; 256];
    let len = buf.len();

    let rc = unsafe { libc::gethostname(buf.as_mut_ptr() as *mut c_char, len) };
    if rc < 0 {
        let errno = take_errno();
        let msg = format_errno(errno, "gethostname".to_string());
        return Err(PyOSError::new_err((errno, msg)));
    }
    if let Some(last) = buf.last_mut() {
        *last = 0;
    }
    
    let cstr = unsafe { CStr::from_ptr(buf.as_ptr() as *const c_char) };
    let os_str = OsString::from_vec(cstr.to_bytes().to_vec());

    os_str
        .into_string()
        .map_err(|_| PyOSError::new_err((EILSEQ, "hostname is not valid UTF-8")))
}

