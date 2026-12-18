/// Creates a node without children.
fn leaf(value: i32) -> Link<i32> {
    node(value, None, None)
}

/// Creates a node with the right height.
fn node(value: i32, left: Link<i32>, right: Link<i32>) -> Link<i32> {
    let height_of = |link: &Link<i32>| link.as_ref().map_or(0, |child| child.height);
    let height = 1 + height_of(&left).max(height_of(&right));
    Some(Box::new(Node {
        value,
        left,
        right,
        height,
    }))
}

/// Describes a tree: 5(2, 8) is a 5 with the children 2 and 8.
fn shape(link: &Link<i32>) -> String {
    match link {
        None => "-".to_string(),
        Some(node) if node.left.is_none() && node.right.is_none() => node.value.to_string(),
        Some(node) => {
            let (left, right) = (shape(&node.left), shape(&node.right));
            format!("{}({left}, {right})", node.value)
        }
    }
}

/// Checks the heights stored in all nodes and returns the height of the tree.
#[track_caller]
fn check_heights(link: &Link<i32>) -> usize {
    let Some(node) = link else { return 0 };
    let height = 1 + check_heights(&node.left).max(check_heights(&node.right));
    let what = format!("the height stored in {}", shape(link));
    check_equal(&what, node.height, height);
    height
}

/// Checks the shape and the heights of a tree.
#[track_caller]
fn check_node(what: &str, link: &Link<i32>, expected: &str) {
    check_equal(what, shape(link), expected.to_string());
    check_heights(link);
}

/// Checks that no node has a side that is more than one level higher than the
/// other.
#[track_caller]
fn check_balance(link: &Link<i32>) {
    if let Some(node) = link {
        let (left, right) = (check_heights(&node.left), check_heights(&node.right));
        if left.abs_diff(right) > 1 {
            let value = node.value;
            panic!("the sides of {value} have the heights {left} and {right}");
        }
        check_balance(&node.left);
        check_balance(&node.right);
    }
}

/// Returns the elements in order.
fn elements(link: &Link<i32>) -> Vec<i32> {
    match link {
        None => vec![],
        Some(node) => {
            let mut result = elements(&node.left);
            result.push(node.value);
            result.extend(elements(&node.right));
            result
        }
    }
}
