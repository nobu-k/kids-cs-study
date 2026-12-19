/// Keeps the left half in the node. Returns the middle key and a node with the right half.
fn split(node: &mut Node) -> (u32, Node) {
    let middle = node.keys.len() / 2;
    //: begin
    let keys = node.keys.split_off(middle + 1);
    let children = if node.children.is_empty() {
        Vec::new()
    } else {
        node.children.split_off(middle + 1)
    };
    let key = node.keys.pop().unwrap();
    (key, Node { keys, children })
    //: end
}
