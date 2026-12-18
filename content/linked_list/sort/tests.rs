#[track_caller]
fn check_sort(values: &[i32]) {
    let mut l = list_of(values);
    l.sort();
    let mut expected = values.to_vec();
    expected.sort();
    let what = format!("the elements of {values:?} after sorting");
    check_equal(&what, elements(&l), expected);
}

fn test_sort_a_few_elements() {
    check_sort(&[7, 2, 9, 5, 1]);
}

fn test_sort_two_elements() {
    check_sort(&[2, 1]);
    check_sort(&[1, 2]);
}

fn test_sort_equal_elements() {
    check_sort(&[3, 1, 3, 2, 1]);
}

fn test_sort_short_lists() {
    check_sort(&[]);
    check_sort(&[7]);
}

fn test_sort_many_elements() {
    let values: Vec<usize> = (0..101).map(|i| (i * 37) % 101).collect();
    let mut l = list_of(&values);
    l.sort();
    for (i, value) in elements(&l).into_iter().enumerate() {
        check_equal(&format!("the element at position {i}"), value, i);
    }
}

fn main() {
    run_tests![
        test_sort_a_few_elements,
        test_sort_two_elements,
        test_sort_equal_elements,
        test_sort_short_lists,
        test_sort_many_elements,
    ];
}
