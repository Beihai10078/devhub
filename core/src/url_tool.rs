use urlencoding::{encode, decode};

pub fn url_encode(input: &str) -> String {
    encode(input).into_owned()
}

pub fn url_decode(input: &str) -> Result<String, String> {
    decode(input)
        .map(|s| s.into_owned())
        .map_err(|e| format!("URL 解码失败: {}", e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encode_decode() {
        let s = "你好世界 hello";
        let encoded = url_encode(s);
        assert_eq!(url_decode(&encoded).unwrap(), s);
    }
}
