#[track_caller]
fn check(numbers: &[u64], low: usize, high: usize) {
    let what = format!("partition({numbers:?}, {low}, {high})");
    let pivot = numbers[(low + high) / 2];
    let mut result = numbers.to_vec();
    let answer = partition(&mut result, low, high);
    let part = &numbers[low..high];
    let smaller = part.iter().filter(|&&number| number < pivot).count();
    let equal = part.iter().filter(|&&number| number == pivot).count();
    check_equal(&what, answer, (low + smaller, low + smaller + equal));

    let (start, end) = answer;
    let what = format!("{what} changes it to {result:?}");
    let (mut before, mut after) = (numbers.to_vec(), result.clone());
    before.sort();
    after.sort();
    check_equal(&format!("{what}. The same numbers"), after, before);
    let groups_are_right = result[low..start].iter().all(|&number| number < pivot)
        && result[start..end].iter().all(|&number| number == pivot)
        && result[end..high].iter().all(|&number| number > pivot);
    check_equal(
        &format!("{what}. The groups are right"),
        groups_are_right,
        true,
    );
    let outside = |list: &[u64]| [&list[..low], &list[high..]].concat();
    check_equal(
        &format!("{what}. The other numbers"),
        outside(&result),
        outside(numbers),
    );
}

fn test_the_example() {
    check(&[5, 2, 9, 5, 1, 7, 5], 0, 7);
}

fn test_no_equal_numbers() {
    check(&[3, 1, 4, 2, 5], 0, 5);
}

fn test_only_equal_numbers() {
    check(&[6, 6, 6, 6], 0, 4);
}

fn test_the_pivot_is_the_smallest_or_largest() {
    check(&[4, 5, 1, 3, 2], 0, 5);
    check(&[4, 5, 9, 3, 2], 0, 5);
}

fn test_one_number() {
    check(&[7], 0, 1);
}

fn test_a_part_of_the_list() {
    check(&[9, 1, 8, 3, 5, 2, 7, 0, 4], 2, 7);
}

fn test_many_numbers() {
    check(&many_numbers(30, 6), 0, 30);
}

fn main() {
    run_tests![
        test_the_example,
        test_no_equal_numbers,
        test_only_equal_numbers,
        test_the_pivot_is_the_smallest_or_largest,
        test_one_number,
        test_a_part_of_the_list,
        test_many_numbers,
    ];
}
