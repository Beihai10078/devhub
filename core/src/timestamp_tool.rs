use chrono::{Local, TimeZone, Utc};

pub fn ts_to_readable(ts: i64) -> String {
    let seconds = if ts > 1_000_000_000_000 { ts / 1000 } else { ts };
    Utc.timestamp_opt(seconds, 0)
        .single()
        .map(|dt| dt.with_timezone(&Local).format("%Y-%m-%d %H:%M:%S").to_string())
        .unwrap_or_else(|| "无效时间戳".to_string())
}

pub fn readable_to_ts(input: &str) -> Result<i64, String> {
    let formats = [
        "%Y-%m-%d %H:%M:%S",
        "%Y-%m-%d %H:%M",
        "%Y/%m/%d %H:%M:%S",
        "%Y-%m-%d",
    ];
    for fmt in &formats {
        if let Ok(dt) = chrono::NaiveDateTime::parse_from_str(input, fmt) {
            return Ok(dt.and_utc().timestamp());
        }
        if let Ok(d) = chrono::NaiveDate::parse_from_str(input, fmt) {
            if let Some(dt) = d.and_hms_opt(0, 0, 0) {
                return Ok(dt.and_utc().timestamp());
            }
        }
    }
    Err(format!("无法解析日期: {}", input))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ts_to_readable() {
        let ts = 1719158400; // 2024-06-23 20:00 UTC
        let result = ts_to_readable(ts);
        assert!(result.contains("2024-06-23"));
    }

    #[test]
    fn test_readable_to_ts() {
        let ts = readable_to_ts("2024-06-23 20:00:00").unwrap();
        assert_eq!(ts, 1719158400);
    }
}
