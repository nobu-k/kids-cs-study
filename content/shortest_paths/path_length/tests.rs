#[track_caller]
fn check(path: &[usize], expected: Option<i64>) {
    let what = format!("g.path_length(&{path:?})");
    check_equal(&what, sample().path_length(path), expected);
}

fn test_one_edge() {
    check(&[0, 2], Some(1));
    check(&[2, 3], Some(8));
}

fn test_several_edges() {
    check(&[0, 1, 3], Some(9));
    check(&[0, 2, 1, 3], Some(8));
}

fn test_one_node() {
    check(&[2], Some(0));
}

fn test_an_edge_is_missing() {
    check(&[0, 3], None);
    check(&[0, 2, 0], None);
    check(&[3, 2, 1], None);
}

fn main() {
    run_tests![
        test_one_edge,
        test_several_edges,
        test_one_node,
        test_an_edge_is_missing,
    ];
}
