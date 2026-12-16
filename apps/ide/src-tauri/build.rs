use std::{fs, path::PathBuf};

fn decode_base64(input: &str) -> Vec<u8> {
    fn value(byte: u8) -> Option<u32> {
        match byte {
            b'A'..=b'Z' => Some((byte - b'A') as u32),
            b'a'..=b'z' => Some((byte - b'a' + 26) as u32),
            b'0'..=b'9' => Some((byte - b'0' + 52) as u32),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }
    let mut output = Vec::new();
    let mut accumulator = 0u32;
    let mut bits = 0u32;
    for byte in input.bytes() {
        if byte == b'=' { break; }
        if byte.is_ascii_whitespace() { continue; }
        let digit = value(byte).expect("invalid base64 in embedded application icon");
        accumulator = (accumulator << 6) | digit;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            output.push((accumulator >> bits) as u8);
            accumulator &= (1u32 << bits) - 1;
        }
    }
    output
}

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let encoded = fs::read_to_string(root.join("icons/icon.png.base64"))
        .expect("missing embedded Axiom3D application icon");
    let png = decode_base64(&encoded);
    assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"), "embedded application icon is not a PNG");
    fs::write(root.join("icons/icon.png"), png).expect("failed to materialize application icon");
    tauri_build::build()
}
