use studyfrog_pdf::cache::{cache_clear, cache_get, cache_len, cache_put, new_crop_cache};

use crate::{sample_crop, sample_key};

#[test]
fn lru_cache_put_get_and_len() {
    let mut cache = new_crop_cache(2);
    assert_eq!(cache_len(&cache), 0);

    let k1 = sample_key(1);
    let k2 = sample_key(2);
    cache_put(&mut cache, k1.clone(), sample_crop(10, 2, 2));
    assert_eq!(cache_len(&cache), 1);
    assert_eq!(cache_get(&mut cache, &k1).unwrap().rgba[0], 10);

    cache_put(&mut cache, k2.clone(), sample_crop(20, 2, 2));
    assert_eq!(cache_len(&cache), 2);
    assert_eq!(cache_get(&mut cache, &k2).unwrap().rgba[0], 20);
}

#[test]
fn lru_cache_eviction_order() {
    let mut cache = new_crop_cache(2);
    let (k1, k2, k3) = (sample_key(1), sample_key(2), sample_key(3));

    cache_put(&mut cache, k1.clone(), sample_crop(1, 1, 1));
    cache_put(&mut cache, k2.clone(), sample_crop(2, 1, 1));
    // k1 is LRU, k2 is MRU. Inserting k3 evicts k1.
    cache_put(&mut cache, k3.clone(), sample_crop(3, 1, 1));

    assert_eq!(cache_len(&cache), 2);
    assert!(cache_get(&mut cache, &k1).is_none());
    assert!(cache_get(&mut cache, &k2).is_some());
    assert!(cache_get(&mut cache, &k3).is_some());
}

#[test]
fn lru_cache_access_promotes_to_mru() {
    let mut cache = new_crop_cache(2);
    let (k1, k2, k3) = (sample_key(1), sample_key(2), sample_key(3));

    cache_put(&mut cache, k1.clone(), sample_crop(1, 1, 1));
    cache_put(&mut cache, k2.clone(), sample_crop(2, 1, 1));

    // Access k1 -> promotes k1 to MRU, making k2 the LRU
    assert!(cache_get(&mut cache, &k1).is_some());

    // Inserting k3 must evict k2, not k1
    cache_put(&mut cache, k3.clone(), sample_crop(3, 1, 1));
    assert!(cache_get(&mut cache, &k1).is_some());
    assert!(cache_get(&mut cache, &k2).is_none());
    assert!(cache_get(&mut cache, &k3).is_some());
}

#[test]
fn lru_cache_update_existing_key_and_zero_capacity() {
    let mut cache = new_crop_cache(2);
    let (k1, k2, k3) = (sample_key(1), sample_key(2), sample_key(3));

    cache_put(&mut cache, k1.clone(), sample_crop(1, 1, 1));
    cache_put(&mut cache, k2.clone(), sample_crop(2, 1, 1));
    // Update k1 -> updates value and moves to front
    cache_put(&mut cache, k1.clone(), sample_crop(99, 1, 1));
    assert_eq!(cache_len(&cache), 2);

    // k2 is LRU; inserting k3 should evict k2
    cache_put(&mut cache, k3, sample_crop(3, 1, 1));
    assert_eq!(cache_get(&mut cache, &k1).unwrap().rgba[0], 99);
    assert!(cache_get(&mut cache, &k2).is_none());

    // Zero capacity cache retains nothing
    let mut zero_cache = new_crop_cache(0);
    cache_put(&mut zero_cache, k1.clone(), sample_crop(1, 1, 1));
    assert_eq!(cache_len(&zero_cache), 0);
    assert!(cache_get(&mut zero_cache, &k1).is_none());
}

#[test]
fn lru_cache_clear() {
    let mut cache = new_crop_cache(5);
    cache_put(&mut cache, sample_key(1), sample_crop(1, 1, 1));
    cache_put(&mut cache, sample_key(2), sample_crop(2, 1, 1));
    assert_eq!(cache_len(&cache), 2);
    cache_clear(&mut cache);
    assert_eq!(cache_len(&cache), 0);
    assert!(cache_get(&mut cache, &sample_key(1)).is_none());
}
