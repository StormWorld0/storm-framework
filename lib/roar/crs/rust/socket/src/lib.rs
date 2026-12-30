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

#[pymodule]
fn rustnet(m: &Bound<'_, PyModule>) -> PyResult<()> {
    consts::register(m)?;
    m.add_class::<r#struct::Socket>()?;
    m.add_function(wrap_pyfunction!(sock_resolver::getaddrinfo, m)?)?;
    m.add_function(wrap_pyfunction!(sock_resolver::getnameinfo, m)?)?;
    Ok(())
}
