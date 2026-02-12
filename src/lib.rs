use base64::{Engine as _, engine::general_purpose};
use std::error::Error;

pub fn hex_to_base64(hex_str: &str) -> Result<String, Box<dyn Error>> {
    let bytes = hex::decode(hex_str)?;
    let b64 = general_purpose::STANDARD.encode(bytes);
    Ok(b64)
}
