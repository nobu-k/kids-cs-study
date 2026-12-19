fn file(size: u64) -> Item {
    Item::File(size)
}

fn folder<const N: usize>(items: [Item; N]) -> Item {
    Item::Folder(items.into())
}

#[track_caller]
fn check(item: Item, expected: u64) {
    check_equal(
        &format!("total_size(&{item:?})"),
        total_size(&item),
        expected,
    );
}

fn test_file() {
    check(file(5), 5);
}

fn test_folder_with_files() {
    check(folder([file(3), file(10), file(4)]), 17);
}

fn test_folder_in_a_folder() {
    check(folder([file(3), folder([file(10), file(4)])]), 17);
}

fn test_many_levels() {
    let inner = folder([file(10), folder([file(4)])]);
    check(folder([file(3), inner, file(5)]), 22);
}

fn test_empty_folder() {
    check(folder([]), 0);
}

fn test_empty_folders_inside() {
    check(folder([folder([]), folder([folder([])]), file(7)]), 7);
}

fn test_100_levels() {
    let mut item = file(1);
    for _ in 0..100 {
        item = folder([item, file(2)]);
    }
    check_equal(
        "the size of 100 folders in each other",
        total_size(&item),
        201,
    );
}

fn main() {
    run_tests![
        test_file,
        test_folder_with_files,
        test_folder_in_a_folder,
        test_many_levels,
        test_empty_folder,
        test_empty_folders_inside,
        test_100_levels,
    ];
}
