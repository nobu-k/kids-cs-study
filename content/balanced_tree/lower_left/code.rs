impl<T: Ord> BalancedTree<T> {
    /// Repairs a node whose left side is two levels higher than its right side.
    /// Returns the root of the balanced tree.
    fn lower_left(mut node: Box<Node<T>>) -> Box<Node<T>> {
        //: begin
        let mut left = node.left.take().unwrap();
        if Self::height(&left.left) < Self::height(&left.right) {
            left = Self::rotate_left(left);
        }
        node.left = Some(left);
        Self::rotate_right(node)
        //: end
    }
}
