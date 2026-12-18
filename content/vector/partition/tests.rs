/// Partitions a part of a vector with the given elements and checks the result.
#[track_caller]
fn check_partition(values: &[i32], low: usize, high: usize) {
    let mut v = vector_of(values);
    let call = format!("partition({low}, {high}) of {values:?}");
    let pivot = values[high - 1];
    let position = v.partition(low, high);
    let result = elements(&v);
    let part = values[low..high].iter().copied();
    let smaller: Vec<i32> = part.filter(|value| *value < pivot).collect();
    check_equal(
        &format!("the result of {call}"),
        position,
        low + smaller.len(),
    );
    check_equal(
        &format!("the pivot's position after {call}"),
        result[position],
        pivot,
    );
    check_equal(
        &format!("the elements left of the pivot after {call}, sorted"),
        sorted(&result[low..position]),
        sorted(&smaller),
    );
    check_equal(
        &format!("all elements after {call}, sorted"),
        sorted(&result),
        sorted(values),
    );
    check_equal(
        &format!("the elements before {low} after {call}"),
        &result[..low],
        &values[..low],
    );
    check_equal(
        &format!("the elements from {high} on after {call}"),
        &result[high..],
        &values[high..],
    );
}

fn sorted(values: &[i32]) -> Vec<i32> {
    let mut copy = values.to_vec();
    copy.sort();
    copy
}

fn test_partition_around_the_last_element() {
    check_partition(&[7, 2, 9, 1, 5], 0, 5);
}

fn test_partition_when_the_pivot_is_the_smallest() {
    check_partition(&[7, 2, 9, 1], 0, 4);
}

fn test_partition_when_the_pivot_is_the_largest() {
    check_partition(&[7, 2, 1, 9], 0, 4);
}

fn test_partition_with_equal_elements() {
    check_partition(&[5, 2, 5, 9, 5], 0, 5);
}

fn test_partition_one_element() {
    check_partition(&[7], 0, 1);
}

fn test_partition_only_a_part() {
    check_partition(&[9, 8, 3, 1, 2, 0, 7], 1, 5);
}

fn main() {
    run_tests![
        test_partition_around_the_last_element,
        test_partition_when_the_pivot_is_the_smallest,
        test_partition_when_the_pivot_is_the_largest,
        test_partition_with_equal_elements,
        test_partition_one_element,
        test_partition_only_a_part,
    ];
}
