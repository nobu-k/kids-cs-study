struct Node {
    value: i64,
    left: Option<Box<Node>>,
    right: Option<Box<Node>>,
}

const SMALLEST: i64 = i64::MIN;
const LARGEST: i64 = i64::MAX;

/// Returns whether the tree is in order, and all its values are between `low` and `high`.
fn is_search_tree(node: &Option<Box<Node>>, low: i64, high: i64) -> bool {
    //: bug
    let Some(node) = node else {
        return true;
    };
    if node.value <= low || node.value >= high {
        return false;
    }
    is_search_tree(&node.left, SMALLEST, node.value)
        && is_search_tree(&node.right, node.value, LARGEST)
    //: begin
    let Some(node) = node else {
        return true;
    };
    if node.value <= low || node.value >= high {
        return false;
    }
    is_search_tree(&node.left, low, node.value) && is_search_tree(&node.right, node.value, high)
    //: end
}
