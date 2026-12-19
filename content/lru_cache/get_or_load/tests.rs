/// Asks for the length of each key, and compares for which ones it had to be calculated.
#[track_caller]
fn check(capacity: usize, keys: &[&str], expected_loads: &[&str]) {
    let mut cache = Cache::new(capacity);
    let mut loads = Vec::new();
    for key in keys {
        let value = cache.get_or_load(key, |key| {
            loads.push(key.to_owned());
            key.len() as i64
        });
        check_equal(
            &format!("get_or_load({key:?}, length)"),
            value,
            key.len() as i64,
        );
    }
    let expected: Vec<String> = expected_loads.iter().map(|key| key.to_string()).collect();
    let what = format!("the keys loaded when asking for {keys:?} with capacity {capacity}");
    check_equal(&what, loads, expected);
}

fn test_the_second_time() {
    check(2, &["cat", "cat"], &["cat"]);
}

fn test_different_keys() {
    check(2, &["cat", "mouse", "cat", "mouse"], &["cat", "mouse"]);
}

fn test_a_forgotten_key_is_loaded_again() {
    check(
        2,
        &["cat", "mouse", "horse", "cat"],
        &["cat", "mouse", "horse", "cat"],
    );
}

fn test_a_recently_used_key_is_not_forgotten() {
    check(
        2,
        &["cat", "mouse", "cat", "horse", "cat"],
        &["cat", "mouse", "horse"],
    );
}

fn main() {
    run_tests![
        test_the_second_time,
        test_different_keys,
        test_a_forgotten_key_is_loaded_again,
        test_a_recently_used_key_is_not_forgotten,
    ];
}
