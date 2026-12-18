impl<T: Ord> BalancedTree<T> {
    /// Sets the height of `node`, using the heights stored in its children.
    fn update_height(node: &mut Node<T>) {
        //: begin
        node.height = 1 + Self::height(&node.left).max(Self::height(&node.right));
        //: end
    }
}
