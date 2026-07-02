use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use pyo3::prelude::*;

use crate::kernel_block::KernelBlock;
use crate::runtime::Runtime;

/// Shared queue of KernelBlocks between Python and Rust.
#[pyclass]
pub struct BlockBus {
    inner: Arc<Mutex<VecDeque<KernelBlock>>>,
}

#[pymethods]
impl BlockBus {
    #[new]
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Mutex::new(VecDeque::new())),
        }
    }

    pub fn size(&self) -> usize {
        self.inner.lock().unwrap().len()
    }

    pub fn is_empty(&self) -> bool {
        self.inner.lock().unwrap().is_empty()
    }

    pub fn publish(&self, block: KernelBlock) {
        self.inner.lock().unwrap().push_back(block);
    }

    pub fn consume(&self) -> Option<KernelBlock> {
        self.inner.lock().unwrap().pop_front()
    }

    pub fn clear(&self) {
        self.inner.lock().unwrap().clear();
    }

    pub fn __repr__(&self) -> String {
        format!("BlockBus(size={})", self.size())
    }
}

/// NodeRuntime — a sovereign compute node that dispatches KernelBlocks.
///
/// Unlike the old design, the bus is passed per-call so a single
/// NodeRuntime can serve multiple buses (or be swapped at runtime).
#[pyclass]
pub struct NodeRuntime {
    runtime: Runtime,
}

#[pymethods]
impl NodeRuntime {
    #[new]
    pub fn new() -> Self {
        Self {
            runtime: Runtime::new(),
        }
    }

    pub fn spawn_agent(&mut self, genome_id: u32) -> u32 {
        self.runtime.spawn_agent(genome_id)
    }

    pub fn agent_count(&self) -> usize {
        self.runtime.agent_count()
    }

    /// Pop one block from `bus`, dispatch it, push results back. No-op if bus empty.
    pub fn step_once(&mut self, bus: &BlockBus) {
        if let Some(block) = bus.consume() {
            let results = self.runtime.dispatch_block(block);
            for r in results {
                bus.publish(r);
            }
        }
    }

    /// Process up to `max_steps` blocks from `bus`.
    pub fn step_many(&mut self, bus: &BlockBus, max_steps: usize) {
        for _ in 0..max_steps {
            if bus.is_empty() {
                break;
            }
            self.step_once(bus);
        }
    }

    pub fn __repr__(&self) -> String {
        format!(
            "NodeRuntime(agents={}, queued=?)",
            self.agent_count()
        )
    }
}
