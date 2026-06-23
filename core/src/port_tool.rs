use std::net::TcpStream;
use std::time::Duration;

const TIMEOUT: Duration = Duration::from_millis(200);

pub fn check_port(host: &str, port: u16) -> bool {
    TcpStream::connect_timeout(
        &format!("{}:{}", host, port).parse().unwrap(),
        TIMEOUT,
    )
    .is_ok()
}

pub fn scan_range(host: &str, start: u16, end: u16) -> Vec<u16> {
    (start..=end)
        .filter(|&port| check_port(host, port))
        .collect()
}

/// 常用端口列表
pub const COMMON_PORTS: &[u16] = &[
    80, 443, 22, 3306, 6379, 27017, 5432, 8080, 3000, 5000, 8000, 8443,
];

pub fn scan_common(host: &str) -> Vec<u16> {
    scan_list(host, COMMON_PORTS)
}

pub fn scan_list(host: &str, ports: &[u16]) -> Vec<u16> {
    ports
        .iter()
        .filter(|&&port| check_port(host, port))
        .copied()
        .collect()
}
