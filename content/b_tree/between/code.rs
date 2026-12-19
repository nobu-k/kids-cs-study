/// Returns all keys from `low` to `high`, in order.
fn between(node: &Node, low: u32, high: u32) -> Vec<u32> {
    let first = node.keys.partition_point(|&key| key < low);
    let last = node.keys.partition_point(|&key| key <= high);
    if node.children.is_empty() {
        return node.keys[first..last].to_vec();
    }
    //: begin
    let mut found = between(&node.children[first], low, high);
    for position in first..last {
        found.push(node.keys[position]);
        found.extend(between(&node.children[position + 1], low, high));
    }
    found
    //: end
}
