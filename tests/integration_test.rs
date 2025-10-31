use lru_cache::LruCache;

#[test]
fn test_library_api() {
    let mut cache = LruCache::new(2);
    
    // Test basic operations
    cache.insert("apple", 10);
    cache.insert("banana", 20);
    
    assert_eq!(cache.get(&"apple"), Some(&10));
    assert_eq!(cache.get(&"banana"), Some(&20));
    assert_eq!(cache.len(), 2);
}

#[test]
fn test_eviction_through_library() {
    let mut cache = LruCache::new(2);
    
    cache.insert("a", 1);
    cache.insert("b", 2);
    cache.insert("c", 3);
    
    // "a" should be evicted
    assert_eq!(cache.get(&"a"), None);
    assert_eq!(cache.get(&"b"), Some(&2));
    assert_eq!(cache.get(&"c"), Some(&3));
}

#[test]
fn test_access_patterns() {
    let mut cache = LruCache::new(3);
    
    cache.insert("first", 1);
    cache.insert("second", 2);
    cache.insert("third", 3);
    
    // Access "first" to mark it as recently used
    cache.get(&"first");
    
    // Insert fourth item - should evict "second", not "first"
    cache.insert("fourth", 4);
    
    assert_eq!(cache.get(&"first"), Some(&1));
    assert_eq!(cache.get(&"second"), None);
    assert_eq!(cache.get(&"third"), Some(&3));
    assert_eq!(cache.get(&"fourth"), Some(&4));
}

#[test]
fn test_update_existing_key() {
    let mut cache = LruCache::new(3);
    
    cache.insert("key", 100);
    assert_eq!(cache.get(&"key"), Some(&100));
    assert_eq!(cache.len(), 1);
    
    // Update existing key
    cache.insert("key", 200);
    assert_eq!(cache.get(&"key"), Some(&200));
    assert_eq!(cache.len(), 1); // Still only one entry
}

#[test]
fn test_numeric_keys() {
    let mut cache = LruCache::new(3);
    
    cache.insert(1, "one");
    cache.insert(2, "two");
    cache.insert(3, "three");
    
    assert_eq!(cache.get(&1), Some(&"one"));
    assert_eq!(cache.get(&2), Some(&"two"));
    assert_eq!(cache.get(&3), Some(&"three"));
    
    // Eviction test
    cache.insert(4, "four");
    assert_eq!(cache.get(&1), None); // First inserted, should be evicted
    assert_eq!(cache.get(&4), Some(&"four"));
}

