fn test_the_example() {
    let mut memory = Memory::from([(1, vec![2]), (2, vec![3]), (3, vec![]), (4, vec![3])]);
    let mut counts = BTreeMap::from([(1, 1), (2, 1), (3, 2), (4, 1)]);
    release(&mut memory, &mut counts, 1);
    let expected = Memory::from([(3, vec![]), (4, vec![3])]);
    check_equal("the memory after release of 1", memory, expected);
    check_equal("the count of 3", counts[&3], 1);
}

fn test_somebody_still_needs_it() {
    let mut memory = Memory::from([(1, vec![]), (2, vec![1])]);
    let mut counts = BTreeMap::from([(1, 2), (2, 1)]);
    release(&mut memory, &mut counts, 1);
    let expected = Memory::from([(1, vec![]), (2, vec![1])]);
    check_equal("the memory after release of 1", memory, expected);
    check_equal("the count of 1", counts[&1], 1);
}

fn test_a_circle_is_never_removed() {
    // A variable refers to 1, and 1 and 2 refer to each other.
    let mut memory = Memory::from([(1, vec![2]), (2, vec![1])]);
    let mut counts = BTreeMap::from([(1, 2), (2, 1)]);
    release(&mut memory, &mut counts, 1);
    let expected = Memory::from([(1, vec![2]), (2, vec![1])]);
    check_equal("the memory after release of 1", memory, expected);
}

fn main() {
    run_tests![
        test_the_example,
        test_somebody_still_needs_it,
        test_a_circle_is_never_removed,
    ];
}
