use std::collections::{HashMap, VecDeque};

#[derive(Debug)]
pub struct LruCache<K, V>
where
    K: Clone + Eq + std::hash::Hash,
{
    capacity: usize,
    map: HashMap<K, V>,
    usage: VecDeque<K>, // front = most recently used
}

impl<K, V> LruCache<K, V>
where
    K: Clone + Eq + std::hash::Hash,
{
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity,
            map: HashMap::new(),
            usage: VecDeque::new(),
        }
    }

    pub fn insert(&mut self, key: K, value: V) {
        if self.capacity == 0 {
            return;
        }
        
        if self.map.contains_key(&key) {
            self.touch(&key);
        } else {
            if self.map.len() == self.capacity {
                self.remove_last();
            }
            self.usage.push_front(key.clone());
        }
        self.map.insert(key, value);
    }

    pub fn get(&mut self, key: &K) -> Option<&V> {
        if self.map.contains_key(key) {
            self.touch(key);
        }
        self.map.get(key)
    }

    fn touch(&mut self, key: &K) {
        self.usage.retain(|k| k != key);
        self.usage.push_front(key.clone());
    }

    fn remove_last(&mut self) {
        if let Some(old_key) = self.usage.pop_back() {
            self.map.remove(&old_key);
        }
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_insert_and_get() {
        let mut cache = LruCache::new(2);
        cache.insert("a", 1);
        assert_eq!(cache.get(&"a"), Some(&1));
    }

    #[test]
    fn evicts_least_recently_used() {
        let mut cache = LruCache::new(2);
        cache.insert("a", 1);
        cache.insert("b", 2);
        cache.insert("c", 3);
        assert_eq!(cache.get(&"a"), None);
        assert_eq!(cache.get(&"b"), Some(&2));
        assert_eq!(cache.get(&"c"), Some(&3));
    }

    #[test]
    fn capacity_zero() {
        let mut cache = LruCache::new(0);
        cache.insert("a", 1);
        assert_eq!(cache.get(&"a"), None);
        assert_eq!(cache.len(), 0);
    }

    #[test]
    fn capacity_one() {
        let mut cache = LruCache::new(1);
        cache.insert("a", 1);
        assert_eq!(cache.get(&"a"), Some(&1));
        cache.insert("b", 2);
        assert_eq!(cache.get(&"a"), None);
        assert_eq!(cache.get(&"b"), Some(&2));
    }

    #[test]
    fn update_existing_key() {
        let mut cache = LruCache::new(2);
        cache.insert("a", 1);
        cache.insert("a", 10);
        assert_eq!(cache.get(&"a"), Some(&10));
        assert_eq!(cache.len(), 1);
    }

    #[test]
    fn get_updates_lru_order() {
        let mut cache = LruCache::new(2);
        cache.insert("a", 1);
        cache.insert("b", 2);
        // Get "a" to mark it as recently used
        assert_eq!(cache.get(&"a"), Some(&1));
        // Insert "c" - should evict "b", not "a"
        cache.insert("c", 3);
        assert_eq!(cache.get(&"a"), Some(&1));
        assert_eq!(cache.get(&"b"), None);
        assert_eq!(cache.get(&"c"), Some(&3));
    }

    #[test]
    fn len_tracks_size() {
        let mut cache = LruCache::new(3);
        assert_eq!(cache.len(), 0);
        cache.insert("a", 1);
        assert_eq!(cache.len(), 1);
        cache.insert("b", 2);
        assert_eq!(cache.len(), 2);
        cache.insert("c", 3);
        assert_eq!(cache.len(), 3);
        cache.insert("d", 4);
        assert_eq!(cache.len(), 3);
    }

    #[test]
    fn touch_functionality() {
        let mut cache = LruCache::new(2);
        cache.insert("a", 1);
        cache.insert("b", 2);
        // Get "a" to mark it as recently used
        cache.get(&"a");
        cache.insert("c", 3);
        assert_eq!(cache.get(&"a"), Some(&1));
        assert_eq!(cache.get(&"b"), None);
        assert_eq!(cache.get(&"c"), Some(&3));
    }

    #[test]
    fn multiple_gets_preserve_order() {
        let mut cache = LruCache::new(3);
        cache.insert("a", 1);
        cache.insert("b", 2);
        cache.insert("c", 3);
        // Access in order: c, b, a
        cache.get(&"c");
        cache.get(&"b");
        cache.get(&"a");
        // Inserting "d" should evict "c" (least recently accessed after the gets)
        cache.insert("d", 4);
        assert_eq!(cache.get(&"c"), None);
        assert_eq!(cache.get(&"a"), Some(&1));
        assert_eq!(cache.get(&"b"), Some(&2));
        assert_eq!(cache.get(&"d"), Some(&4));
    }

    #[test]
    fn different_types() {
        let mut cache = LruCache::new(2);
        cache.insert(1u32, "one");
        cache.insert(2u32, "two");
        assert_eq!(cache.get(&1), Some(&"one"));
        assert_eq!(cache.get(&2), Some(&"two"));
    }
}
