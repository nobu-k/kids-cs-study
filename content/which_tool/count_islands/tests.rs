#[track_caller]
fn check(rows: &[&str], expected: usize) {
    check_equal(
        &format!("count_islands({rows:?})"),
        count_islands(rows),
        expected,
    );
}

fn test_one_cell() {
    check(&["..", ".#"], 1);
}

fn test_only_water() {
    check(&["...", "..."], 0);
}

fn test_only_land() {
    check(&["###", "###"], 1);
}

fn test_corners_do_not_connect() {
    check(&["#.#", ".#.", "#.#"], 5);
}

fn test_the_example() {
    check(&["##...#", "#...##", "...#..", ".#.#.."], 4);
}

fn test_islands_with_bays() {
    check(&["#.#", "#.#", "###"], 1);
    check(&["#####", "#...#", "#.#.#", "#...#", "#####"], 2);
}

fn test_a_very_long_island() {
    let full = "#".repeat(61);
    let left = "#".to_owned() + &".".repeat(60);
    let right = ".".repeat(60) + "#";
    let rows: Vec<&str> = (0..101)
        .map(|y| match y % 4 {
            1 => right.as_str(),
            3 => left.as_str(),
            _ => full.as_str(),
        })
        .collect();
    check_equal(
        "the islands on a map with one very long island",
        count_islands(&rows),
        1,
    );
}

fn main() {
    run_tests![
        test_one_cell,
        test_only_water,
        test_only_land,
        test_corners_do_not_connect,
        test_the_example,
        test_islands_with_bays,
        test_a_very_long_island,
    ];
}
