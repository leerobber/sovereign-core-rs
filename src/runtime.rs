use pyo3::prelude::*;
use crate::kernel_block::KernelBlock;
use crate::semantic_word::SemanticWord;

#[derive(Clone, Debug)]
#[pyclass(name = "Agent")]
pub struct Agent {
    #[pyo3(get)]
    pub id: u32,
    #[pyo3(get)]
    pub genome_id: u32,
}

#[pymethods]
impl Agent {
    pub fn __repr__(&self) -> String {
        format!("Agent(id={}, genome_id={})", self.id, self.genome_id)
    }
}

#[pyclass(name = "Runtime")]
pub struct Runtime {
    agents: Vec<Agent>,
    next_id: u32,
    hooks: Vec<PyObject>,
}

#[pymethods]
impl Runtime {
    #[new]
    pub fn new() -> Self {
        Self { agents: Vec::new(), next_id: 1, hooks: Vec::new() }
    }

    pub fn spawn_agent(&mut self, genome_id: u32) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        self.agents.push(Agent { id, genome_id });
        id
    }

    pub fn kill_agent(&mut self, id: u32) -> bool {
        if let Some(pos) = self.agents.iter().position(|a| a.id == id) {
            self.agents.remove(pos);
            true
        } else {
            false
        }
    }

    pub fn agent_count(&self) -> usize {
        self.agents.len()
    }

    pub fn agent_ids(&self) -> Vec<u32> {
        self.agents.iter().map(|a| a.id).collect()
    }

    pub fn dispatch_block(&mut self, block: KernelBlock) -> Vec<KernelBlock> {
        if block.words.is_empty() {
            return Vec::new();
        }
        let word = SemanticWord::decode(block.words[0]);
        // Route to registered WASM agent or echo (host handles in wasm_host layer).
        // Default: echo block with intent acknowledged.
        let mut out = block.clone();
        out.words = vec![SemanticWord {
            type_: word.type_,
            intent: word.intent,
            channel: 0, // SYSTEM
            priority: word.priority,
            confidence: word.confidence,
            payload_ref: word.payload_ref,
        }.encode()];
        vec![out]
    }

    pub fn add_hook(&mut self, _py: Python<'_>, cb: PyObject) {
        self.hooks.push(cb);
    }

    pub fn status(&self) -> std::collections::HashMap<String, usize> {
        let mut m = std::collections::HashMap::new();
        m.insert("agents".to_string(), self.agents.len());
        m
    }
}
