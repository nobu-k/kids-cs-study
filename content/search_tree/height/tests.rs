#[track_caller]
fn check_height(root: Link<i32>, expected: usize) {
    let what = format!("the height of {}", shape(&root));
    check_equal(&what, SearchTree { root }.height(), expected);
}

fn test_height_of_an_empty_tree() {
    check_height(None, 0);
}

fn test_height_of_one_node() {
    check_height(leaf(5), 1);
}

fn test_height_of_a_full_tree() {
    check_height(sample().root, 3);
}

fn test_height_when_one_side_is_higher() {
    let left = node(3, node(2, leaf(1), None), None);
    check_height(node(5, left, leaf(8)), 4);
    check_height(node(5, leaf(3), node(7, None, leaf(8))), 3);
}

fn test_height_of_a_tree_that_is_a_list() {
    let end = node(3, None, leaf(4));
    check_height(node(1, None, node(2, None, end)), 4);
}

fn main() {
    run_tests![
        test_height_of_an_empty_tree,
        test_height_of_one_node,
        test_height_of_a_full_tree,
        test_height_when_one_side_is_higher,
        test_height_of_a_tree_that_is_a_list,
    ];
}
