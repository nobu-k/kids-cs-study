#[track_caller]
fn check(l: &mut LinkedList<i32>, position: usize, expected: Option<i32>) {
    let value = l.link_at(position).as_ref().map(|node| node.value);
    let what = format!("the element behind l.link_at({position})");
    check_equal(&what, value, expected);
}

fn test_each_position() {
    let mut l = list_of(&[7, 2, 9]);
    check(&mut l, 0, Some(7));
    check(&mut l, 1, Some(2));
    check(&mut l, 2, Some(9));
}

fn test_the_link_at_the_end() {
    check(&mut list_of(&[7, 2, 9]), 3, None);
    check(&mut LinkedList::new(), 0, None);
}

fn test_the_list_can_be_changed_there() {
    let mut l = list_of(&[7, 2, 9]);
    *l.link_at(2) = None;
    check_equal("the elements without the link 2", elements(&l), vec![7, 2]);
}

fn test_the_list_is_too_short() {
    let mut l = list_of(&[7, 2, 9]);
    check_panics("l.link_at(4)", || {
        l.link_at(4);
    });
}

fn main() {
    run_tests![
        test_each_position,
        test_the_link_at_the_end,
        test_the_list_can_be_changed_there,
        test_the_list_is_too_short,
    ];
}
