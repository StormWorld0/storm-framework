mod parse;
mod r#struct;
mod prelude;
mod fd;
mod core;
mod errors;

use pyo3::prelude::*;

#[pymodule]
fn _socket(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<r#struct::Socket>()?;
    Ok(())
}
