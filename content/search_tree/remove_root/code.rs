impl<T: Ord> SearchTree<T> {
    /// Removes the element of `node` from the tree below it. Returns the remaining
    /// tree, which can be empty.
    fn remove_root(mut node: Box<Node<T>>) -> Link<T> {
        //: begin
        match (node.left.take(), node.right.take()) {
            (None, child) | (child, None) => child,
            (left, Some(right)) => {
                let (next, rest) = Self::take_min(right);
                node.value = next;
                node.left = left;
                node.right = rest;
                Some(node)
            }
        }
        //: end
    }
}
