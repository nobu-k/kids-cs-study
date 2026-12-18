#[track_caller]
fn check_hash(key: &str, expected: u64) {
    let what = format!("the hash of {key:?}");
    check_equal(&what, HashMap::<i32>::hash(key), expected);
}

fn test_hash_of_one_byte() {
    check_hash("a", 97);
}

fn test_hash_of_several_bytes() {
    check_hash("cat", 98262);
}

fn test_the_order_of_the_bytes_matters() {
    check_hash("ab", 3105);
    check_hash("ba", 3135);
}

fn test_hash_of_an_empty_text() {
    check_hash("", 0);
}

fn test_hash_of_a_long_text() {
    check_hash("a hash map finds its keys quickly", 16341252093797124579);
}

fn test_hashes_are_spread_over_the_buckets() {
    let m: HashMap<i32> = HashMap::new();
    let mut counts = [0; 4];
    for i in 0..100 {
        counts[m.bucket_index(&format!("key {i}"))] += 1;
    }
    if counts.iter().any(|&count| count < 10) {
        panic!("the numbers of keys in the buckets are very uneven: {counts:?}");
    }
}

fn main() {
    run_tests![
        test_hash_of_one_byte,
        test_hash_of_several_bytes,
        test_the_order_of_the_bytes_matters,
        test_hash_of_an_empty_text,
        test_hash_of_a_long_text,
        test_hashes_are_spread_over_the_buckets,
    ];
}
