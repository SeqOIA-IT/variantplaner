use pyo3::types::PyModuleMethods;
use pyo3_polars::PolarsAllocator;

mod variantid;

#[pyo3::pymodule]
fn _internal(
    _py: pyo3::marker::Python,
    m: &pyo3::Bound<pyo3::types::PyModule>,
) -> pyo3::PyResult<()> {
    m.add("__version__", env!("CARGO_PKG_VERSION"))?;
    Ok(())
}

#[global_allocator]
static ALLOC: PolarsAllocator = PolarsAllocator::new();
