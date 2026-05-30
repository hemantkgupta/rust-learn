//! Phase 1 project: an in-memory key-value store.
//!
//! This is deliberately the seed of every later project — Phase 2 makes it
//! thread-safe (`Arc<Mutex<…>>`), Phase 3 puts it behind an async TCP server,
//! Phase 4 exposes it over gRPC, and Phase 5 replicates it with Raft.
//!
//! Concepts exercised here: `HashMap` ownership, `String` vs `&str`, `Option`
//! vs `Result`, custom error types with `thiserror`, and unit tests.

use std::collections::HashMap;
use thiserror::Error;

/// Errors the store can return.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum KvError {
    #[error("key not found: {0}")]
    KeyNotFound(String),
}

/// A simple in-memory key-value store.
#[derive(Debug, Default)]
pub struct KvStore {
    map: HashMap<String, String>,
}

impl KvStore {
    /// Create an empty store.
    pub fn new() -> Self {
        KvStore::default()
    }

    /// Insert or overwrite a value. Takes ownership of both key and value.
    pub fn set(&mut self, key: String, value: String) {
        self.map.insert(key, value);
    }

    /// Look up a value. Returns a clone so callers don't borrow the store.
    /// (Later projects will revisit this to avoid the clone.)
    pub fn get(&self, key: &str) -> Option<String> {
        self.map.get(key).cloned()
    }

    /// Remove a key, erroring if it wasn't present.
    pub fn remove(&mut self, key: &str) -> Result<(), KvError> {
        self.map
            .remove(key)
            .map(|_| ())
            .ok_or_else(|| KvError::KeyNotFound(key.to_string()))
    }

    /// Number of stored keys.
    pub fn len(&self) -> usize {
        self.map.len()
    }

    /// Whether the store is empty.
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_then_get() {
        let mut store = KvStore::new();
        store.set("name".to_string(), "ferris".to_string());
        assert_eq!(store.get("name"), Some("ferris".to_string()));
    }

    #[test]
    fn get_missing_is_none() {
        let store = KvStore::new();
        assert_eq!(store.get("nope"), None);
    }

    #[test]
    fn overwrite_replaces_value() {
        let mut store = KvStore::new();
        store.set("k".to_string(), "v1".to_string());
        store.set("k".to_string(), "v2".to_string());
        assert_eq!(store.get("k"), Some("v2".to_string()));
        assert_eq!(store.len(), 1);
    }

    #[test]
    fn remove_existing_ok() {
        let mut store = KvStore::new();
        store.set("k".to_string(), "v".to_string());
        assert_eq!(store.remove("k"), Ok(()));
        assert_eq!(store.get("k"), None);
    }

    #[test]
    fn remove_missing_errors() {
        let mut store = KvStore::new();
        assert_eq!(
            store.remove("ghost"),
            Err(KvError::KeyNotFound("ghost".to_string()))
        );
    }
}
