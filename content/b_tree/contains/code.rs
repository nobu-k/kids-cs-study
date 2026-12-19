/// Returns whether the key is in the tree below this node.
fn contains(node: &Node, key: u32) -> bool {
    //: begin
    let position = node.keys.partition_point(|&other| other < key);
    if node.keys.get(position) == Some(&key) {
        return true;
    }
    if node.children.is_empty() {
        return false;
    }
    contains(&node.children[position], key)
    //: end
}
