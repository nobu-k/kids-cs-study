#[track_caller]
fn check_split(values: &[i32], first: &[i32], second: &[i32]) {
    let mut l = list_of(values);
    let second_half = l.split();
    let what = format!("the first half of {values:?}");
    check_equal(&what, elements(&l), first.to_vec());
    let what = format!("the second half of {values:?}");
    check_equal(&what, elements(&second_half), second.to_vec());
}

fn test_split_an_even_number_of_elements() {
    check_split(&[7, 2, 9, 5], &[7, 2], &[9, 5]);
}

fn test_split_an_odd_number_of_elements() {
    check_split(&[7, 2, 9, 5, 1], &[7, 2, 9], &[5, 1]);
}

fn test_split_short_lists() {
    check_split(&[7, 2], &[7], &[2]);
    check_split(&[7], &[7], &[]);
    check_split(&[], &[], &[]);
}

fn test_split_many_elements() {
    let values: Vec<i32> = (0..100).collect();
    check_split(&values, &values[..50], &values[50..]);
}

fn main() {
    run_tests![
        test_split_an_even_number_of_elements,
        test_split_an_odd_number_of_elements,
        test_split_short_lists,
        test_split_many_elements,
    ];
}
