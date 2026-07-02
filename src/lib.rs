mod semantic_word;
mod kernel_block;
mod runtime;
mod wasm_host;
mod block_bus;

use pyo3::prelude::*;

#[pymodule]
fn sovereign_core_rs(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<semantic_word::SemanticWord>()?;
    m.add_class::<kernel_block::KernelBlock>()?;
    m.add_class::<runtime::Agent>()?;
    m.add_class::<runtime::Runtime>()?;
    m.add_class::<wasm_host::WasmAgent>()?;
    m.add_class::<wasm_host::WasmHost>()?;
    m.add_class::<block_bus::BlockBus>()?;
    m.add_class::<block_bus::NodeRuntime>()?;
    Ok(())
}
