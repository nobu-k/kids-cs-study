impl<T: Ord> SearchTree<T> {
    /// Returns all elements, level by level, each from left to right.
    pub fn level_order(&self) -> Vec<&T> {
        //: begin
        let mut result = Vec::new();
        let mut queue = VecDeque::from([&self.root]);
        while let Some(link) = queue.pop_front() {
            if let Some(node) = link {
                result.push(&node.value);
                queue.push_back(&node.left);
                queue.push_back(&node.right);
            }
        }
        result
        //: end
    }
}
