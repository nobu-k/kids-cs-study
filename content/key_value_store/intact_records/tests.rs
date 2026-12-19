#[track_caller]
fn check(records: &[&str], expected: Vec<&str>) {
    let what = format!("intact_records(&{records:?})");
    check_equal(&what, intact_records(records), expected);
}

fn test_the_last_record_is_damaged() {
    check(&["11:set size 10", "12:set name An"], vec!["set size 10"]);
}

fn test_everything_is_fine() {
    check(&["7:set a 1", "8:delete a"], vec!["set a 1", "delete a"]);
}

fn test_nothing_after_the_damage_counts() {
    check(&["7:set a 1", "9:set b", "7:set c 3"], vec!["set a 1"]);
}

fn test_a_colon_in_the_text() {
    check(
        &["12:set time 9:3", "8:set t 93"],
        vec!["set time 9:3", "set t 93"],
    );
}

fn test_no_records() {
    check(&[], vec![]);
}

fn main() {
    run_tests![
        test_the_last_record_is_damaged,
        test_everything_is_fine,
        test_nothing_after_the_damage_counts,
        test_a_colon_in_the_text,
        test_no_records,
    ];
}
