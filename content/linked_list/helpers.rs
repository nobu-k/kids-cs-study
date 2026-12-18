/// Creates a linked list with the given elements.
fn list_of<T: Clone>(values: &[T]) -> LinkedList<T> {
    let mut result = LinkedList::new();
    for value in values.iter().rev() {
        result.head = Some(Box::new(Node {
            value: value.clone(),
            next: result.head.take(),
        }));
    }
    result
}

/// Returns a copy of the elements.
fn elements<T: Clone>(list: &LinkedList<T>) -> Vec<T> {
    let mut result = Vec::new();
    let mut link = &list.head;
    while let Some(node) = link {
        result.push(node.value.clone());
        link = &node.next;
    }
    result
}
