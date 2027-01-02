use crate::sock_resolver as sock;
use crate::prelude::*;
use std::ptr;
use std::mem::{size_of, zeroed, self, align_of};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

pub enum SockAddr {
    V4(sockaddr_in),
    V6(sockaddr_in6),
}

impl SockAddr {
    pub fn v4(ip: Ipv4Addr, port: u16) -> Self {
        let mut raw: sockaddr_in = unsafe { zeroed() };
        raw.sin_family = libc::AF_INET as sa_family_t;
        raw.sin_port = port.to_be();
        raw.sin_addr.s_addr = u32::from_ne_bytes(ip.octets());
        Self::V4(raw)
    }

    pub fn v6(ip: Ipv6Addr, port: u16, flowinfo: u32, scope_id: u32) -> Self {
        let mut raw: sockaddr_in6 = unsafe { zeroed() };
        raw.sin6_family = libc::AF_INET6 as sa_family_t;
        raw.sin6_port = port.to_be();
        raw.sin6_flowinfo = flowinfo.to_be();
        raw.sin6_addr.s6_addr = ip.octets();
        raw.sin6_scope_id = scope_id;
        Self::V6(raw)
    }

    pub fn parse_v4(ip: &str, port: u16) -> Result<Self, libc::c_int> {
        match ip.parse::<IpAddr>() {
            Ok(IpAddr::V4(v4)) => Ok(Self::v4(v4, port)),
            _ => Err(libc::EINVAL),
        }
    }

    pub fn parse_v6(ip: &str, port: u16, flow: u32, scope: u32) -> Result<Self, libc::c_int> {
        match ip.parse::<IpAddr>() {
            Ok(IpAddr::V6(v6)) => Ok(Self::v6(v6, port, flow, scope)),
            _ => Err(libc::EINVAL),
        }
    }

    pub fn parse_v46(ip: &str, port: u16, flow: u32, scope: u32) -> Result<Self, libc::c_int> {
        match ip.parse::<IpAddr>() {
            Ok(IpAddr::V4(v4)) => Ok(Self::v4(v4, port)),
            Ok(IpAddr::V6(v6)) => Ok(Self::v6(v6, port, flow, scope)),
            _ => Err(libc::EINVAL),
        }
    }

    pub fn as_ptr_len(&self) -> (*const sockaddr, socklen_t) {
        match self {
            Self::V4(raw) => (raw as *const _ as *const sockaddr, size_of::<sockaddr_in>() as socklen_t),
            Self::V6(raw) => (raw as *const _ as *const sockaddr, size_of::<sockaddr_in6>() as socklen_t),
        }
    }
}


pub fn parse_sockaddr(addr: &sockaddr_storage, addr_len: socklen_t) -> PyResult<(String, u16)> {
    unsafe {
        match addr.ss_family as c_int {
            libc::AF_INET => {
                if (addr_len as usize) < size_of::<sockaddr_in>() {
                    return Err(PyOSError::new_err("Invalid IPv4 sockaddr length"));
                }
                let ipv4 = &*(addr as *const _ as *const sockaddr_in);
                let ip = Ipv4Addr::from(u32::from_be(ipv4.sin_addr.s_addr));
                let port = u16::from_be(ipv4.sin_port);
                Ok((ip.to_string(), port))
            }
            libc::AF_INET6 => {
                if (addr_len as usize) < size_of::<sockaddr_in6>() {
                    return Err(PyOSError::new_err("Invalid IPv6 sockaddr length"));
                }
                let ipv6 = &*(addr as *const _ as *const sockaddr_in6);
                let ip = Ipv6Addr::from(ipv6.sin6_addr.s6_addr);
                let port = u16::from_be(ipv6.sin6_port);
                Ok((ip.to_string(), port))
            }
            _ => Err(PyOSError::new_err("Unsupported address family (parse_sockaddr)")),
        }
    }
}


pub fn parse_ip_and_zone(ip_str: &str) -> (&str, Option<u32>) {
    match ip_str.split_once('%') {
        Some((ip, zone)) => {
            let parsed_zone = zone.parse::<u32>().ok();
            (ip, parsed_zone)
        }
        None => (ip_str, None),
    }
}


pub fn parse_args(
    _py: Python<'_>,
    addr: &Bound<'_, PyTuple>, 
    cls: &Socket,
) -> PyResult<(String, u16, u32, u32)> {
    let len = addr.len();
    if len < 2 || len > 4 {
        return Err(PyTypeError::new_err("address only supports 2 or 4 elements"));
    }
    
    let family: i32 = cls.family as i32;
    let stype: i32 = cls.stype as i32;
    let proto: i32 = cls.proto as i32;
    let flags: i32 = 0;

    let host: String = addr.get_item(0)?.extract()?;
    let port: u16 = addr.get_item(1)?.extract()?;
    let port: String = port.to_string();
    
    let result = sock::getaddrinfo(_py, Some(host.as_str()), Some(port.as_str()), family, stype, proto, flags)?;
    let first = result.first().ok_or_else(|| {
        PyValueError::new_err("getaddrinfo returned no results")
    })?;
    
    let sockaddr = first.bind(_py).get_item(4)?;
    let fhost: String = sockaddr.get_item(0)?.extract()?;
    let fport: u16 = sockaddr.get_item(1)?.extract()?;

    let sockaddr_len = sockaddr.len()?;
    
    let flow: u32 = if len >= 3 {
        addr.get_item(2)?.extract()?
    } else if sockaddr_len >= 3 {
        sockaddr.get_item(2)?.extract()?
    } else {
        0
    };

    let scope: u32 = if len >= 4 {
        addr.get_item(3)?.extract()?
    } else if sockaddr_len >= 4 {
        sockaddr.get_item(3)?.extract()?
    } else {
        0
    };

    Ok((fhost, fport, flow, scope))
}

// Used by getnameinfo
pub fn parse_args_2(addr: &Bound<'_, PyTuple>) -> PyResult<(String, u16, u32, u32)> {
    let len = addr.len();
    if len < 2 || len > 4 {
        return Err(PyTypeError::new_err("address only supports 2 or 4 elements"));
    }

    let host: String = addr.get_item(0)?.extract()?;
    let port: u16 = addr.get_item(1)?.extract()?;
    
    let flow: u32 = if len >= 3 {
        addr.get_item(2)?.extract()?
    } else {
        0
    };
    let scope: u32 = if len >= 4 {
        addr.get_item(3)?.extract()?
    } else {
        0
    };
    
    Ok((host, port, flow, scope))
}

#[repr(align(16))]
pub struct AlignedControlBuf {
    data: Vec<u8>,
}

impl AlignedControlBuf {
    pub fn zeroed(len: usize) -> Self {
        Self { data: vec![0u8; len] }
    }

    pub fn as_mut_ptr_and_len(&mut self) -> (*mut c_void, usize) {
        if self.data.is_empty() {
            (ptr::null_mut(), 0)
        } else {
            (self.data.as_mut_ptr().cast::<c_void>(), self.data.len())
        }
    }
}

enum CmsgPayload {
    Raw(Vec<u8>),
    Fds(Vec<c_int>),
}

impl CmsgPayload {
    fn byte_len(&self) -> usize {
        match self {
            Self::Raw(b) => b.len(),
            Self::Fds(fds) => fds.len() * size_of::<c_int>(),
        }
    }
}

/// `ancdata` format: iterable of `(level, cmsg_type, data)`.
/// For `(SOL_SOCKET, SCM_RIGHTS)`, `data` can be an iterable of `int` (raw FD)
/// or a `bytes`-like whose length is a multiple of `size_of::<c_int>()`.
pub fn pack_ancdata(
    py: Python<'_>,
    ancdata: Option<&Bound<'_, PyAny>>,
) -> PyResult<Option<AlignedControlBuf>> {
    let Some(obj) = ancdata else {
        return Ok(None);
    };
    if obj.is_none() {
        return Ok(None);
    }

    let items: Vec<(c_int, c_int, Py<PyAny>)> = obj.extract()?;
    if items.is_empty() {
        return Ok(None);
    }

    let mut total_space: usize = 0;
    let mut entries: Vec<(c_int, c_int, CmsgPayload)> = Vec::with_capacity(items.len());

    for (level, ctype, payload) in items {
        let bound = payload.bind(py);
        let parsed = if level == SOL_SOCKET && ctype == SCM_RIGHTS {
            if let Ok(fds) = bound.extract::<Vec<c_int>>() {
                for &fd in &fds {
                    if fd < 0 {
                        return Err(PyValueError::new_err("SCM_RIGHTS fd must be non-negative"));
                    }
                }
                CmsgPayload::Fds(fds)
            } else {
                let raw: Vec<u8> = bound.extract()?;
                if raw.len() % size_of::<c_int>() != 0 {
                    return Err(PyValueError::new_err(
                        "SCM_RIGHTS payload length must be multiple of sizeof(c_int)",
                    ));
                }
                let mut fds = Vec::with_capacity(raw.len() / size_of::<c_int>());
                for chunk in raw.chunks_exact(size_of::<c_int>()) {
                    let fd = c_int::from_ne_bytes(chunk.try_into().unwrap());
                    if fd < 0 {
                        return Err(PyValueError::new_err("SCM_RIGHTS fd must be non-negative"));
                    }
                    fds.push(fd);
                }
                CmsgPayload::Fds(fds)
            }
        } else {
            let raw: Vec<u8> = bound.extract()?;
            CmsgPayload::Raw(raw)
        };

        let len_u32 = u32::try_from(parsed.byte_len())
            .map_err(|_| PyOverflowError::new_err("ancdata entry too large"))?;
        let space = unsafe { CMSG_SPACE(len_u32 as c_uint) } as usize;
        total_space = total_space
            .checked_add(space)
            .ok_or_else(|| PyOverflowError::new_err("ancdata total size overflow"))?;

        entries.push((level, ctype, parsed));
    }

    let mut buf = AlignedControlBuf::zeroed(total_space);

    unsafe {
        let mut hdr: msghdr = mem::zeroed();
        let (ptr_ctrl, len_ctrl) = buf.as_mut_ptr_and_len();
        hdr.msg_control = ptr_ctrl;
        hdr.msg_controllen = len_ctrl as _;

        let mut cmsg: *mut cmsghdr = CMSG_FIRSTHDR(&hdr);
        for (level, ctype, payload) in entries {
            if cmsg.is_null() {
                return Err(PyValueError::new_err("control buffer overflow during pack"));
            }

            let data_len = payload.byte_len();
            let data_len_u32 = u32::try_from(data_len)
                .map_err(|_| PyOverflowError::new_err("cmsg length overflow"))?;

            (*cmsg).cmsg_level = level;
            (*cmsg).cmsg_type = ctype;
            (*cmsg).cmsg_len = CMSG_LEN(data_len_u32 as c_uint) as _;

            let dst: *mut c_uchar = CMSG_DATA(cmsg);
            match payload {
                CmsgPayload::Raw(bytes) => {
                    if !bytes.is_empty() {
                        ptr::copy_nonoverlapping(bytes.as_ptr(), dst, bytes.len());
                    }
                }
                CmsgPayload::Fds(fds) => {
                    for (i, fd) in fds.iter().enumerate() {
                        let target = (dst as *mut c_int).add(i);
                        ptr::write_unaligned(target, *fd);
                    }
                }
            }
            cmsg = CMSG_NXTHDR(&hdr, cmsg);
        }
    }
    Ok(Some(buf))
}

/// Unpack `msg_control` from `msghdr` into `list[(level, cmsg_type, payload)]`.
/// - `SCM_RIGHTS` -> `list[int]` (New raw FD in this process; must be closed/wrap by the caller).
/// - Others -> raw `bytes` (POSIX wire-faithful).
pub fn unpack_ancdata(py: Python<'_>, msg: &msghdr) -> PyResult<Py<PyList>> {
    let list = PyList::empty(py);
    if msg.msg_control.is_null() || msg.msg_controllen == 0 {
        return Ok(list.unbind());
    }
    
    if (msg.msg_control as usize) % align_of::<cmsghdr>() != 0 {
        return Err(PyValueError::new_err("unaligned msg_control pointer"));
    }

    unsafe {
        let ctrl_start = msg.msg_control as usize;
        let ctrl_end = ctrl_start.saturating_add(msg.msg_controllen as usize);
        let hdr_overhead = CMSG_LEN(0) as usize;

        let mut cmsg = CMSG_FIRSTHDR(msg);
        while !cmsg.is_null() {
            let cur = cmsg as usize;
            if cur < ctrl_start || cur >= ctrl_end {
                break;
            }

            let level = (*cmsg).cmsg_level;
            let ctype = (*cmsg).cmsg_type;
            let cmsg_len = (*cmsg).cmsg_len as usize;
            if cmsg_len < hdr_overhead || cur.saturating_add(cmsg_len) > ctrl_end {
                break;
            }

            let data_len = cmsg_len - hdr_overhead;
            let src: *mut c_uchar = CMSG_DATA(cmsg);

            let payload_py: Py<PyAny> = if level == SOL_SOCKET && ctype == SCM_RIGHTS {
                let count = data_len / size_of::<c_int>();
                let mut fds = Vec::with_capacity(count);
                for i in 0..count {
                    let fd = ptr::read_unaligned((src as *const c_int).add(i));
                    fds.push(fd);
                }
                PyList::new(py, &fds)?.into_any().unbind()
            } else {
                let slice = std::slice::from_raw_parts(src, data_len);
                PyBytes::new(py, slice).into_any().unbind()
            };

            let item = PyTuple::new(
                py,
                &[
                    level.into_pyobject(py)?.into_any(),
                    ctype.into_pyobject(py)?.into_any(),
                    payload_py.bind(py).clone(),
                ],
            )?;
            list.append(item)?;
            cmsg = CMSG_NXTHDR(msg, cmsg);
        }
    }
    Ok(list.unbind())
}
