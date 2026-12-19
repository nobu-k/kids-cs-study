impl<T: Ord> BalancedTree<T> {
    /// The mirror image of lower_left, for a right side that is too high.
    fn lower_right(mut node: Box<Node<T>>) -> Box<Node<T>> {
        let mut right = node.right.take().unwrap();
        if Self::height(&right.right) < Self::height(&right.left) {
            right = Self::rotate_right(right);
        }
        node.right = Some(right);
        Self::rotate_left(node)
    }

    /// Updates the height of `node` and repairs it if one side is too high. The sides
    /// may differ by two levels at most. Returns the root of the balanced tree.
    fn rebalance(mut node: Box<Node<T>>) -> Box<Node<T>> {
        //: begin
        Self::update_height(&mut node);
        if Self::height(&node.left) > Self::height(&node.right) + 1 {
            return Self::lower_left(node);
        }
        if Self::height(&node.right) > Self::height(&node.left) + 1 {
            return Self::lower_right(node);
        }
        node
        //: end
    }
}
