use pyo3::prelude::*;

include!(concat!(env!("OUT_DIR"), "/socket_consts_table.rs"));

pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    for &(name, val) in SOCKET_CONSTS {
        m.add(name, val)?;
    }
    Ok(())
}
