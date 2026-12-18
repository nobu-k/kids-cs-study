impl<T: Ord> SearchTree<T> {
    /// Returns all elements in ascending order.
    pub fn in_order(&self) -> Vec<&T> {
        let mut result = Vec::new();
        Self::visit(&self.root, &mut result);
        result
    }

    /// Appends the elements of a tree to `result`, in order.
    fn visit<'a>(link: &'a Link<T>, result: &mut Vec<&'a T>) {
        //: begin
        if let Some(node) = link {
            Self::visit(&node.left, result);
            result.push(&node.value);
            Self::visit(&node.right, result);
        }
        //: end
    }
}
