impl<T: Ord> BalancedTree<T> {
    /// Makes the right child of `node` the root, and returns it. `node` becomes the
    /// left child of the new root.
    fn rotate_left(mut node: Box<Node<T>>) -> Box<Node<T>> {
        //: begin
        let mut root = node.right.take().unwrap();
        node.right = root.left.take();
        Self::update_height(&mut node);
        root.left = Some(node);
        Self::update_height(&mut root);
        root
        //: end
    }
}
