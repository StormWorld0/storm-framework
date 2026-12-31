mod consts;
mod utils;
mod parse;
mod r#struct;
mod prelude;
mod errors;
mod helper;
mod sock_fd;
mod sock_io;
mod sock_core;
mod sock_options;
mod sock_inspector;
mod sock_resolver;
use pyo3::prelude::*;

/// rustnet -> A pymodule is the first entry point and registers pyclass, pyfunction, etc.
/// Rustnet pymodule register list:
///     constants -> A large list containing constants to use in socket operations.
///     socket -> A pyclass socket module to create socket network operations.
///     getaddrinfo -> A pyfunction that translates hostname and network information.
///     getnameinfo -> A pyfunction that performs resolution of a socket address into a hostname and service name.
///     gethostname -> A pyfunction that retrieves the local network hostname of the operating system.
///
/// List of pyclass socket registers:
///     socket() -> Create TCP/UDP/etc socket!
///     bind() -> Bind to the specified address!
///     listen() -> Listening to currently connected client connections!
///     accept() -> Accepting connected client connections!
///     detach() -> Transferring ownership of File Descriptor!
///     shutdown() -> Sending EOF signal on send/recv operation!
///     fileno() -> Retrieving available socket descriptor files!
///     connect() -> To connect to the specified peer!
///     close() -> Closing the active socket connection!
///     sendall() -> Sending byte data and ensuring all data is sent!
///     send() -> Sending byte data without ensuring all data is sent!
///     recv() -> Reading the buffer received from the kernel!
///     sendfileall() -> Send files and make sure all files are sent!
///     sendfile() -> Send files in count number without looping operation!
///     sendto() -> Send data to the specified address!
///     recvfrom() -> Read the buffer received from the kernel and see who sent it!
///     sendmsg() -> Sending data and/or ancillary data via socket!
///     recvmsg() -> Receive data and/or ancillary data via socket!
///     nsectotimeval() -> Creating a POSIX timeval structure!
///     setsockopttimeval() -> Change the timeout limit on the socket descriptor file!
///     setsockopt() -> Change options on socket descriptor file!
///     getsockopt() -> Get the options that the socket file descriptor has!
///     getsockname() -> Get the address currently in use!
///     getpeername() -> Get the address of the server you are contacting!
///     settimeout() -> Change the timeout on sockets globally!
///     gettimeout() -> Taking the timeout that the global socket has!
///     setblocking() -> Change the blocking or non-blocking status of a file descriptor!
///     getblocking() -> Get the blocking or non-blocking status of a file descriptor!
///
/// List of constants prefixes :
///     AF_, PF_, SOCK_, IPPROTO_, IPPORT_, INADDR_, SOL_, 
///     SO_, TCP_, UDP_, IP_, IPV6_, MSG_, SHUT_, SOMAXCONN, 
///     AI_, EAI_, NI_.
/// Use of constants example: rustnet.AF_INET, rustnet.SOCK_STREAM.
/// Constants are taken directly from libc on the operating system,
/// so availability will depend on the operating system.
#[pymodule]
fn rustnet(m: &Bound<'_, PyModule>) -> PyResult<()> {
    consts::register(m)?;
    m.add_class::<r#struct::Socket>()?;
    m.add_function(wrap_pyfunction!(sock_resolver::getaddrinfo, m)?)?;
    m.add_function(wrap_pyfunction!(sock_resolver::getnameinfo, m)?)?;
    m.add_function(wrap_pyfunction!(sock_resolver::gethostname, m)?)?;
    Ok(())
}
