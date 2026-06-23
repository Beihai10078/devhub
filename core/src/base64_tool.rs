use base64::{engine::general_purpose::STANDARD, Engine};

pub fn encode(input: &str) -> String {
    STANDARD.encode(input.as_bytes())
}

pub fn decode(input: &str) -> Result<String, String> {
    let bytes = STANDARD
        .decode(input.trim())
        .map_err(|e| format!("Base64 解码失败: {}", e))?;
    String::from_utf8(bytes).map_err(|e| format!("不是有效 UTF-8: {}", e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encode_decode() {
        let s = "Hello DevHub";
        let encoded = encode(s);
        assert_eq!(decode(&encoded).unwrap(), s);
    }
}
