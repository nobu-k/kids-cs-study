#[track_caller]
fn check(mut node: Node, left: &str, key: u32, right: &str) {
    let what = format!("split(&mut {})", text_of(&node));
    let (middle, new) = split(&mut node);
    check_equal(&format!("the key that {what} returns"), middle, key);
    check_equal("the left node", text_of(&node).as_str(), left);
    check_equal("the right node", text_of(&new).as_str(), right);
}

fn test_a_leaf() {
    check(Node::leaf(&[10, 20, 30, 40, 50]), "(10 20)", 30, "(40 50)");
}

fn test_with_children() {
    let leaves = [5, 15, 25, 35, 45, 55].map(|number| Node::leaf(&[number]));
    let node = Node {
        keys: vec![10, 20, 30, 40, 50],
        children: leaves.to_vec(),
    };
    check(
        node,
        "(10 20 | (5) (15) (25))",
        30,
        "(40 50 | (35) (45) (55))",
    );
}

fn main() {
    run_tests![test_a_leaf, test_with_children];
}
