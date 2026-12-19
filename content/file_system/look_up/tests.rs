#[track_caller]
fn check(folders: &BTreeMap<u32, BTreeMap<&str, u32>>, path: &str, expected: Option<u32>) {
    let what = format!("look_up(&{folders:?}, {path:?})");
    check_equal(&what, look_up(folders, path), expected);
}

fn test_a_file() {
    check(
        &BTreeMap::from([
            (0, BTreeMap::from([("etc", 2), ("home", 4)])),
            (4, BTreeMap::from([("notes.txt", 9), ("photos", 6)])),
        ]),
        "/home/notes.txt",
        Some(9),
    );
}

fn test_a_folder() {
    check(
        &BTreeMap::from([
            (0, BTreeMap::from([("etc", 2), ("home", 4)])),
            (4, BTreeMap::from([("notes.txt", 9), ("photos", 6)])),
        ]),
        "/home",
        Some(4),
    );
}

fn test_the_root() {
    check(&BTreeMap::from([(0, BTreeMap::from([]))]), "/", Some(0));
}

fn test_it_does_not_exist() {
    check(
        &BTreeMap::from([(0, BTreeMap::from([("home", 4)])), (4, BTreeMap::from([]))]),
        "/home/cat.png",
        None,
    );
    check(
        &BTreeMap::from([(0, BTreeMap::from([("home", 4)])), (4, BTreeMap::from([]))]),
        "/work/cat.png",
        None,
    );
}

fn test_a_file_is_no_folder() {
    check(
        &BTreeMap::from([(0, BTreeMap::from([("notes.txt", 9)]))]),
        "/notes.txt/more",
        None,
    );
}

fn main() {
    run_tests![
        test_a_file,
        test_a_folder,
        test_the_root,
        test_it_does_not_exist,
        test_a_file_is_no_folder,
    ];
}
