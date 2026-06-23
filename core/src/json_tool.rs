use serde_json::Value;

pub fn format(input: &str) -> Result<String, String> {
    let v: Value = serde_json::from_str(input)
        .map_err(|e| format!("JSON 解析失败: {}", e))?;
    serde_json::to_string_pretty(&v)
        .map_err(|e| format!("JSON 格式化失败: {}", e))
}

pub fn compress(input: &str) -> Result<String, String> {
    let v: Value = serde_json::from_str(input)
        .map_err(|e| format!("JSON 解析失败: {}", e))?;
    serde_json::to_string(&v)
        .map_err(|e| format!("JSON 压缩失败: {}", e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format() {
        let ugly = r#"{"name":"DevHub","version":1,"tools":["b64","ts"]}"#;
        let pretty = format(ugly).unwrap();
        assert!(pretty.contains('\n'));
    }

    #[test]
    fn test_compress() {
        let pretty = "{\n  \"a\": 1\n}";
        let compact = compress(pretty).unwrap();
        assert!(!compact.contains('\n'));
    }
}
