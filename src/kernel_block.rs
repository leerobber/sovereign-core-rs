use pyo3::prelude::*;

#[derive(Clone, Debug)]
#[pyclass(name = "KernelBlock")]
pub struct KernelBlock {
    #[pyo3(get, set)]
    pub agent_id: u32,
    #[pyo3(get, set)]
    pub genome_id: u32,
    #[pyo3(get, set)]
    pub creds_token: u32,
    #[pyo3(get, set)]
    pub task_id: u32,
    #[pyo3(get, set)]
    pub words: Vec<u64>,
    #[pyo3(get, set)]
    pub metrics_ref: u32,
}

#[pymethods]
impl KernelBlock {
    #[new]
    pub fn new(
        agent_id: u32,
        genome_id: u32,
        creds_token: u32,
        task_id: u32,
        words: Vec<u64>,
        metrics_ref: u32,
    ) -> Self {
        Self { agent_id, genome_id, creds_token, task_id, words, metrics_ref }
    }

    pub fn has_permission(&self, bit: u8) -> bool {
        (self.creds_token & (1 << bit)) != 0
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut buf = Vec::new();
        buf.extend_from_slice(&self.agent_id.to_le_bytes());
        buf.extend_from_slice(&self.genome_id.to_le_bytes());
        buf.extend_from_slice(&self.creds_token.to_le_bytes());
        buf.extend_from_slice(&self.task_id.to_le_bytes());
        buf.extend_from_slice(&(self.words.len() as u32).to_le_bytes());
        for &w in &self.words {
            buf.extend_from_slice(&w.to_le_bytes());
        }
        buf.extend_from_slice(&self.metrics_ref.to_le_bytes());
        buf
    }

    #[staticmethod]
    pub fn from_bytes(data: &[u8]) -> PyResult<Self> {
        if data.len() < 20 {
            return Err(pyo3::exceptions::PyValueError::new_err("block too short"));
        }
        let agent_id  = u32::from_le_bytes(data[0..4].try_into().unwrap());
        let genome_id = u32::from_le_bytes(data[4..8].try_into().unwrap());
        let creds     = u32::from_le_bytes(data[8..12].try_into().unwrap());
        let task_id   = u32::from_le_bytes(data[12..16].try_into().unwrap());
        let n_words   = u32::from_le_bytes(data[16..20].try_into().unwrap()) as usize;
        let words_end = 20 + n_words * 8;
        if data.len() < words_end + 4 {
            return Err(pyo3::exceptions::PyValueError::new_err("block truncated"));
        }
        let mut words = Vec::with_capacity(n_words);
        for i in 0..n_words {
            let off = 20 + i * 8;
            words.push(u64::from_le_bytes(data[off..off+8].try_into().unwrap()));
        }
        let metrics_ref = u32::from_le_bytes(data[words_end..words_end+4].try_into().unwrap());
        Ok(Self { agent_id, genome_id, creds_token: creds, task_id, words, metrics_ref })
    }

    pub fn __repr__(&self) -> String {
        format!(
            "KernelBlock(agent_id={}, genome_id={}, task_id={}, words={} words)",
            self.agent_id, self.genome_id, self.task_id, self.words.len()
        )
    }
}
