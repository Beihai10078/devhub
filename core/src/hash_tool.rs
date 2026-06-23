use md5::Digest;
use sha2::{Sha256, Digest as Sha256Digest};
use sha1::{Sha1, Digest as Sha1Digest};

pub fn md5_hash(input: &str) -> String {
    let digest = md5::Md5::digest(input.as_bytes());
    format!("{:x}", digest)
}

pub fn sha1_hash(input: &str) -> String {
    let mut h = Sha1::new();
    h.update(input.as_bytes());
    format!("{:x}", h.finalize())
}

pub fn sha256_hash(input: &str) -> String {
    let mut h = Sha256::new();
    h.update(input.as_bytes());
    format!("{:x}", h.finalize())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_md5() {
        assert_eq!(md5_hash("hello"), "5d41402abc4b2a76b9719d911017c592");
    }

    #[test]
    fn test_sha256() {
        let result = sha256_hash("hello");
        assert_eq!(result.len(), 64);
    }
}
