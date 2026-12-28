pub mod logscan;

use sha2::{Sha256, Digest};

fn generate_key(seed: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(seed.as_bytes());
    let result = hasher.finalize();
    result.iter().map(|b| format!("{:02x}", b)).collect()
}

trait DataSource {
    fn fetch(&self) -> String;
}

struct FileSource {
    path: String,
}

impl DataSource for FileSource {
    fn fetch(&self) -> String {
        std::fs::read_to_string(&self.path).unwrap_or_default()
    }
}

fn main() {
    let key = generate_key("test_seed");
    println!("Generated key: {}", key);
}

#[cfg(test)]
mod tests {
    use super::*;

    struct MockSource {
        value: String,
    }

    impl DataSource for MockSource {
        fn fetch(&self) -> String {
            self.value.clone()
        }
    }

    #[test]
    fn generate_key_is_deterministic() {
        assert_eq!(generate_key("alpha"), generate_key("alpha"));
    }

    #[test]
    fn generate_key_differs_for_different_seed() {
        assert_ne!(generate_key("alpha"), generate_key("beta"));
    }

    #[test]
    fn generate_key_handles_empty_seed_without_panicking() {
        assert!(!generate_key("").is_empty());
    }

    #[test]
    fn mock_source_success() {
        let mock = MockSource { value: "valid_seed".to_string() };
        let seed = mock.fetch();
        assert!(!seed.is_empty());
        let key = generate_key(&seed);
        assert!(!key.is_empty());
    }

    #[test]
    fn mock_source_empty() {
        let mock = MockSource { value: String::new() };
        let seed = mock.fetch();
        assert!(seed.is_empty());
        let key = generate_key(&seed);
        assert!(!key.is_empty());
    }

    #[test]
    fn file_source_missing_file_returns_empty() {
        let source = FileSource { path: "/nonexistent/file".to_string() };
        assert!(source.fetch().is_empty());
    }
}
