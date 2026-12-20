use super::*;

const MIB: usize = 1024 * 1024;

fn names(cache: &PictureCache<&'static str>) -> Vec<String> {
    cache.entries.iter().map(|e| e.key.clone()).collect()
}

#[test]
fn the_least_recently_used_picture_is_dropped_first() {
    let mut cache = PictureCache::default();
    insert(&mut cache, "a", "A", 20 * MIB);
    insert(&mut cache, "b", "B", 20 * MIB);
    insert(&mut cache, "c", "C", 20 * MIB);
    // 60 MiB fits the 64 MiB budget: nothing is dropped yet.
    assert_eq!(names(&cache), ["a", "b", "c"]);
    assert_eq!(lookup(&mut cache, "a"), Some("A"));
    // The look-up made "a" the newest, so the next picture drops "b", not "a".
    insert(&mut cache, "d", "D", 20 * MIB);
    assert_eq!(names(&cache), ["c", "a", "d"]);
    assert!(cache.bytes <= CACHE_BUDGET_BYTES);
}

#[test]
fn a_picture_held_again_replaces_its_entry_without_doubling_its_bytes() {
    let mut cache = PictureCache::default();
    insert(&mut cache, "a", "A", 30 * MIB);
    insert(&mut cache, "a", "A2", 30 * MIB);
    assert_eq!(names(&cache), ["a"]);
    assert_eq!(cache.bytes, 30 * MIB);
    assert_eq!(lookup(&mut cache, "a"), Some("A2"));
}

#[test]
fn a_miss_is_not_held_and_the_newest_picture_is_never_dropped() {
    let mut cache = PictureCache::default();
    assert_eq!(lookup(&mut cache, "missing"), None);
    insert(&mut cache, "big", "B", 100 * MIB);
    assert_eq!(names(&cache), ["big"]);
}
