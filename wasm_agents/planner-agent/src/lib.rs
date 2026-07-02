// WASM planner agent — no_std, no external deps.
// Wire protocol: input = KernelBlock bytes; output = [u32 length][KernelBlock bytes]

static mut OUT_BUF: [u8; 4096] = [0u8; 4096];

/// Entry point called by the Rust host WasmHost::call_agent.
///
/// ptr/len point to KernelBlock bytes in linear memory.
/// Returns a pointer where [u32 little-endian length][result bytes] are written.
/// Returns 0 on error.
#[no_mangle]
pub unsafe extern "C" fn handle_block(ptr: *const u8, len: usize) -> *mut u8 {
    let input = core::slice::from_raw_parts(ptr, len);

    // Minimum block: 4+4+4+4+4 = 20 bytes header + metrics_ref
    if input.len() < 20 {
        return core::ptr::null_mut();
    }

    let agent_id  = read_u32(input, 0);
    let genome_id = read_u32(input, 4);
    let creds     = read_u32(input, 8);
    let task_id   = read_u32(input, 12);
    let n_words   = read_u32(input, 16) as usize;

    let words_start = 20;
    let words_end = words_start + n_words * 8;
    if input.len() < words_end + 4 {
        return core::ptr::null_mut();
    }

    // Decode first SemanticWord and build a PLAN response
    let (out_word_count, out_words) = if n_words > 0 {
        let raw = read_u64(input, words_start);
        let (type_, intent, channel, priority, confidence, payload_ref) = decode_semantic_word(raw);
        // Planner: set intent=2 (PLAN), type=6 (RESULT), boost confidence slightly
        let new_confidence = if confidence < 65000 { confidence + 500 } else { 65535 };
        let out_word = encode_semantic_word(6, 2, channel, priority, new_confidence, payload_ref);
        (1u32, out_word)
    } else {
        (0u32, 0u64)
    };

    let metrics_ref = read_u32(input, words_end);

    // Serialise output KernelBlock into OUT_BUF at offset 4 (reserve 4 bytes for length prefix)
    let mut off = 4usize;
    write_u32(&mut OUT_BUF, off, agent_id);   off += 4;
    write_u32(&mut OUT_BUF, off, genome_id);  off += 4;
    write_u32(&mut OUT_BUF, off, creds);      off += 4;
    write_u32(&mut OUT_BUF, off, task_id);    off += 4;
    write_u32(&mut OUT_BUF, off, out_word_count); off += 4;
    if out_word_count > 0 {
        write_u64(&mut OUT_BUF, off, out_words); off += 8;
    }
    write_u32(&mut OUT_BUF, off, metrics_ref); off += 4;

    let payload_len = (off - 4) as u32;
    write_u32(&mut OUT_BUF, 0, payload_len);

    OUT_BUF.as_mut_ptr()
}

// ── helpers ──────────────────────────────────────────────────────────────────

fn read_u32(buf: &[u8], off: usize) -> u32 {
    u32::from_le_bytes([buf[off], buf[off+1], buf[off+2], buf[off+3]])
}

fn read_u64(buf: &[u8], off: usize) -> u64 {
    u64::from_le_bytes([
        buf[off], buf[off+1], buf[off+2], buf[off+3],
        buf[off+4], buf[off+5], buf[off+6], buf[off+7],
    ])
}

fn write_u32(buf: &mut [u8], off: usize, v: u32) {
    let bytes = v.to_le_bytes();
    buf[off..off+4].copy_from_slice(&bytes);
}

fn write_u64(buf: &mut [u8], off: usize, v: u64) {
    let bytes = v.to_le_bytes();
    buf[off..off+8].copy_from_slice(&bytes);
}

fn decode_semantic_word(w: u64) -> (u8, u8, u8, u8, u16, u16) {
    (
        ((w >> 56) & 0xFF) as u8,
        ((w >> 48) & 0xFF) as u8,
        ((w >> 40) & 0xFF) as u8,
        ((w >> 32) & 0xFF) as u8,
        ((w >> 16) & 0xFFFF) as u16,
        (w & 0xFFFF) as u16,
    )
}

fn encode_semantic_word(
    type_: u8, intent: u8, channel: u8, priority: u8,
    confidence: u16, payload_ref: u16,
) -> u64 {
    ((type_ as u64) << 56)
    | ((intent as u64) << 48)
    | ((channel as u64) << 40)
    | ((priority as u64) << 32)
    | ((confidence as u64) << 16)
    | (payload_ref as u64)
}
