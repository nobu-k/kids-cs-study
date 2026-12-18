impl<T: Ord> BalancedTree<T> {
    /// Makes the left child of `node` the root, and returns it. `node` becomes the
    /// right child of the new root.
    fn rotate_right(mut node: Box<Node<T>>) -> Box<Node<T>> {
        //: begin
        let mut root = node.left.take().unwrap();
        node.left = root.right.take();
        Self::update_height(&mut node);
        root.right = Some(node);
        Self::update_height(&mut root);
        root
        //: end
    }
}
