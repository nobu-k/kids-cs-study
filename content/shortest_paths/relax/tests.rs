type Distances<'a> = &'a [Option<i64>];

/// Relaxes an edge, given as (target, weight).
#[track_caller]
fn check(before: Distances, source: usize, edge: (usize, i64), after: Distances, improved: bool) {
    let mut distances = before.to_vec();
    let (target, weight) = edge;
    let result = Graph::relax(&mut distances, source, &Edge { target, weight });
    let what = format!(
        "the distances {before:?} after relaxing {source} to {target} with weight {weight}"
    );
    check_equal(&what, distances, after.to_vec());
    check_equal("the returned value", result, improved);
}

fn test_a_shorter_way() {
    let before = [Some(0), Some(4), Some(1)];
    check(&before, 2, (1, 2), &[Some(0), Some(3), Some(1)], true);
}

fn test_a_longer_way() {
    let before = [Some(0), Some(4), Some(1)];
    check(&before, 2, (1, 7), &before, false);
}

fn test_a_way_of_the_same_length() {
    let before = [Some(0), Some(4), Some(1)];
    check(&before, 2, (1, 3), &before, false);
}

fn test_the_first_way_to_a_node() {
    let before = [Some(0), None, Some(1)];
    check(&before, 2, (1, 9), &[Some(0), Some(10), Some(1)], true);
}

fn test_the_source_has_not_been_reached() {
    let before = [Some(0), Some(4), None];
    check(&before, 2, (1, 2), &before, false);
    let before = [Some(0), None, None];
    check(&before, 2, (1, 2), &before, false);
}

fn test_a_negative_weight() {
    let before = [Some(0), Some(4), Some(5)];
    check(&before, 2, (1, -3), &[Some(0), Some(2), Some(5)], true);
}

fn main() {
    run_tests![
        test_a_shorter_way,
        test_a_longer_way,
        test_a_way_of_the_same_length,
        test_the_first_way_to_a_node,
        test_the_source_has_not_been_reached,
        test_a_negative_weight,
    ];
}
