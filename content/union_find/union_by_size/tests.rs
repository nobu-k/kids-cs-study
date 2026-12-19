/// Performs the unions and compares the parents, and the sizes of the roots.
#[track_caller]
fn check(unions: &[(usize, usize)], expected_parents: &[usize], expected_sizes: &[(usize, usize)]) {
    let mut parents: Vec<usize> = (0..expected_parents.len()).collect();
    let mut sizes = vec![1; parents.len()];
    for &(a, b) in unions {
        union_by_size(&mut parents, &mut sizes, a, b);
    }
    check_equal(
        &format!("the parents after the unions {unions:?}"),
        &parents[..],
        expected_parents,
    );
    let roots = (0..parents.len()).filter(|&root| parents[root] == root);
    let root_sizes: Vec<(usize, usize)> = roots.map(|root| (root, sizes[root])).collect();
    check_equal(
        &format!("the roots and their sizes after the unions {unions:?}"),
        &root_sizes[..],
        expected_sizes,
    );
}

fn test_the_same_size() {
    check(&[(0, 1)], &[0, 0, 2], &[(0, 2), (2, 1)]);
    check(&[(1, 0)], &[1, 1, 2], &[(1, 2), (2, 1)]);
}

fn test_the_second_tree_is_smaller() {
    check(&[(0, 1), (1, 2)], &[0, 0, 0], &[(0, 3)]);
}

fn test_the_first_tree_is_smaller() {
    check(&[(0, 1), (2, 1)], &[0, 0, 0], &[(0, 3)]);
}

fn test_two_larger_trees() {
    check(
        &[(0, 1), (2, 3), (2, 4), (1, 4)],
        &[2, 0, 2, 2, 2],
        &[(2, 5)],
    );
}

fn test_the_result() {
    let (mut parents, mut sizes) = ([0, 1, 2], [1, 1, 1]);
    check_equal(
        "uniting two groups",
        union_by_size(&mut parents, &mut sizes, 0, 1),
        true,
    );
    check_equal(
        "uniting them again",
        union_by_size(&mut parents, &mut sizes, 1, 0),
        false,
    );
    check_equal("the size after that", sizes[0], 2);
}

fn test_the_trees_stay_low() {
    let count = 1024;
    let mut parents: Vec<usize> = (0..count).collect();
    let mut sizes = vec![1; count];
    for element in 1..count {
        union_by_size(&mut parents, &mut sizes, element, element - 1);
    }
    let mut steps = 0;
    for mut element in 0..count {
        while parents[element] != element {
            element = parents[element];
            steps += 1;
        }
    }
    check_equal(
        "all elements together are at most 10240 steps from the root",
        steps <= 10240,
        true,
    );
}

fn main() {
    run_tests![
        test_the_same_size,
        test_the_second_tree_is_smaller,
        test_the_first_tree_is_smaller,
        test_two_larger_trees,
        test_the_result,
        test_the_trees_stay_low,
    ];
}
