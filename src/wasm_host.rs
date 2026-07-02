use pyo3::prelude::*;
use wasmtime::{Engine, Store, Module, Linker};
use crate::kernel_block::KernelBlock;

/// A loaded WASM agent module.
#[pyclass(name = "WasmAgent")]
pub struct WasmAgent {
    wasm_bytes: Vec<u8>,
    name: String,
}

#[pymethods]
impl WasmAgent {
    #[getter]
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn __repr__(&self) -> String {
        format!("WasmAgent(name={}, bytes={})", self.name, self.wasm_bytes.len())
    }
}

/// Host that loads and executes WASM agent components.
#[pyclass(name = "WasmHost")]
pub struct WasmHost {
    engine: Engine,
}

#[pymethods]
impl WasmHost {
    #[new]
    pub fn new() -> Self {
        Self { engine: Engine::default() }
    }

    pub fn load_agent(&self, wasm_bytes: Vec<u8>, name: Option<String>) -> PyResult<WasmAgent> {
        // Validate the bytes are valid WASM.
        Module::new(&self.engine, &wasm_bytes)
            .map_err(|e| pyo3::exceptions::PyValueError::new_err(format!("invalid WASM: {e}")))?;
        Ok(WasmAgent { wasm_bytes, name: name.unwrap_or_else(|| "unnamed".to_string()) })
    }

    pub fn call_agent(&self, agent: &WasmAgent, block: &KernelBlock) -> PyResult<Vec<KernelBlock>> {
        let block_bytes = block.to_bytes();

        let module = Module::new(&self.engine, &agent.wasm_bytes)
            .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(format!("module load: {e}")))?;

        let mut store = Store::new(&self.engine, ());
        let mut linker: Linker<()> = Linker::new(&self.engine);

        // Import a simple linear memory if the component needs one.
        // Many simple agents export their own memory.
        let instance = linker
            .instantiate(&mut store, &module)
            .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(format!("instantiate: {e}")))?;

        // Get exported memory
        let memory = instance
            .get_memory(&mut store, "memory")
            .ok_or_else(|| pyo3::exceptions::PyRuntimeError::new_err("no exported memory"))?;

        // Write block bytes to wasm memory at offset 0
        memory
            .write(&mut store, 0, &block_bytes)
            .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(format!("mem write: {e}")))?;

        // Call handle_block(ptr=0, len=block_bytes.len()) -> result_ptr
        let handle_block = instance
            .get_typed_func::<(i32, i32), i32>(&mut store, "handle_block")
            .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(format!("no handle_block: {e}")))?;

        let result_ptr = handle_block
            .call(&mut store, (0, block_bytes.len() as i32))
            .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(format!("call: {e}")))?;

        if result_ptr == 0 {
            return Ok(Vec::new());
        }

        // Read result: first 4 bytes = length, then the block bytes
        let mut len_buf = [0u8; 4];
        memory
            .read(&store, result_ptr as usize, &mut len_buf)
            .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(format!("read len: {e}")))?;
        let result_len = u32::from_le_bytes(len_buf) as usize;

        let mut result_bytes = vec![0u8; result_len];
        memory
            .read(&store, result_ptr as usize + 4, &mut result_bytes)
            .map_err(|e| pyo3::exceptions::PyRuntimeError::new_err(format!("read result: {e}")))?;

        let out_block = KernelBlock::from_bytes(&result_bytes)?;
        Ok(vec![out_block])
    }
}
