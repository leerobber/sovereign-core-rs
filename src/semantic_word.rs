use pyo3::prelude::*;

#[derive(Clone, Copy, Debug)]
#[pyclass(name = "SemanticWord")]
pub struct SemanticWord {
    #[pyo3(get, set)]
    pub type_: u8,
    #[pyo3(get, set)]
    pub intent: u8,
    #[pyo3(get, set)]
    pub channel: u8,
    #[pyo3(get, set)]
    pub priority: u8,
    #[pyo3(get, set)]
    pub confidence: u16,
    #[pyo3(get, set)]
    pub payload_ref: u16,
}

#[pymethods]
impl SemanticWord {
    #[new]
    pub fn new(
        type_: u8,
        intent: u8,
        channel: u8,
        priority: u8,
        confidence: u16,
        payload_ref: u16,
    ) -> Self {
        Self { type_, intent, channel, priority, confidence, payload_ref }
    }

    pub fn encode(&self) -> u64 {
        let mut w: u64 = 0;
        w |= (self.type_ as u64) << 56;
        w |= (self.intent as u64) << 48;
        w |= (self.channel as u64) << 40;
        w |= (self.priority as u64) << 32;
        w |= (self.confidence as u64) << 16;
        w |= self.payload_ref as u64;
        w
    }

    #[staticmethod]
    pub fn decode(w: u64) -> Self {
        Self {
            type_: ((w >> 56) & 0xFF) as u8,
            intent: ((w >> 48) & 0xFF) as u8,
            channel: ((w >> 40) & 0xFF) as u8,
            priority: ((w >> 32) & 0xFF) as u8,
            confidence: ((w >> 16) & 0xFFFF) as u16,
            payload_ref: (w & 0xFFFF) as u16,
        }
    }

    pub fn confidence_f(&self) -> f64 {
        self.confidence as f64 / 65535.0
    }

    pub fn __repr__(&self) -> String {
        format!(
            "SemanticWord(type={}, intent={}, channel={}, priority={}, confidence={:.3}, payload_ref={})",
            self.type_, self.intent, self.channel, self.priority,
            self.confidence_f(), self.payload_ref
        )
    }
}

