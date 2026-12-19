#[track_caller]
fn check(
    folders: &BTreeMap<&str, Vec<&str>>,
    sizes: &BTreeMap<&str, u64>,
    name: &str,
    expected: u64,
) {
    let what = format!("total_size(&{folders:?}, &{sizes:?}, {name:?})");
    check_equal(&what, total_size(folders, sizes, name), expected);
}

fn test_three_levels() {
    check(
        &BTreeMap::from([
            ("home", vec!["notes.txt", "photos"]),
            ("old", vec!["dog.png"]),
            ("photos", vec!["cat.png", "old"]),
        ]),
        &BTreeMap::from([("cat.png", 4000), ("dog.png", 1100), ("notes.txt", 20)]),
        "home",
        5120,
    );
}

fn test_a_single_file() {
    check(
        &BTreeMap::from([]),
        &BTreeMap::from([("cat.png", 4000)]),
        "cat.png",
        4000,
    );
}

fn test_an_empty_folder() {
    check(
        &BTreeMap::from([("new", vec![])]),
        &BTreeMap::from([]),
        "new",
        0,
    );
}

fn main() {
    run_tests![test_three_levels, test_a_single_file, test_an_empty_folder,];
}
