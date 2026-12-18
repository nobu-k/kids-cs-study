Arrays keep their elements side by side in one block. That makes it fast to jump to an element, but
slow to insert one, and when the block is full, everything has to move to a larger one.

A **linked list** has no block. Every element lives in its own small piece of memory, a **node**,
which also holds a link to the next node. The list itself only knows the first one, the **head**:

```text
head -> [ 7 | next ] -> [ 2 | next ] -> [ 9 | next ] -> None
```

To add an element at the front, no other element has to move. Only the links change:

```text
push_front(5)

head -> [ 5 | next ] -> [ 7 | next ] -> [ 2 | next ] -> [ 9 | next ] -> None
```

### Your task

Write `push_front`. Create a new node whose next node is the old head, and make it the new head. Does
your code also work if the list is empty?

In Rust, every node *owns* the next one, so you cannot have two links to the same node.
`self.head.take()` moves the old head out of the list and leaves `None` behind. You can then move it
into the new node. `Box::new` puts the node into its own piece of memory.

### Cost

O(1), always. There is no buffer that has to grow.

### In standard libraries

Rust `LinkedList::push_front` · C++ `std::forward_list::push_front` · Python has no linked list
