//! The mod's private state as the logic uses it: the host's `state` in the mod, a map in unit
//! tests, which run with no host imports.

#[cfg(test)]
use std::collections::BTreeMap;

pub trait Store {
    fn get(&self, key: &str) -> Option<Vec<u8>>;
    fn put(&mut self, key: &str, value: &[u8]);
}

/// A stored counter; missing or broken counts as 0.
pub fn number(store: &impl Store, key: &str) -> u32 {
    store
        .get(key)
        .and_then(|b| String::from_utf8(b).ok()?.parse().ok())
        .unwrap_or(0)
}

/// A map, for unit tests.
#[cfg(test)]
#[derive(Default)]
pub struct Memory(BTreeMap<String, Vec<u8>>);

#[cfg(test)]
impl Memory {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

#[cfg(test)]
impl Store for Memory {
    fn get(&self, key: &str) -> Option<Vec<u8>> {
        self.0.get(key).cloned()
    }
    fn put(&mut self, key: &str, value: &[u8]) {
        self.0.insert(key.into(), value.into());
    }
}
