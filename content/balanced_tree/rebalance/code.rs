impl<T: Ord> BalancedTree<T> {
    /// Updates the height of `node` and rotates if one side is too high. The sides
    /// may differ by two levels at most. Returns the root of the balanced tree.
    fn rebalance(mut node: Box<Node<T>>) -> Box<Node<T>> {
        //: begin
        Self::update_height(&mut node);
        if Self::height(&node.left) > Self::height(&node.right) + 1 {
            let mut left = node.left.take().unwrap();
            if Self::height(&left.left) < Self::height(&left.right) {
                left = Self::rotate_left(left);
            }
            node.left = Some(left);
            return Self::rotate_right(node);
        }
        if Self::height(&node.right) > Self::height(&node.left) + 1 {
            let mut right = node.right.take().unwrap();
            if Self::height(&right.right) < Self::height(&right.left) {
                right = Self::rotate_right(right);
            }
            node.right = Some(right);
            return Self::rotate_left(node);
        }
        node
        //: end
    }
}
