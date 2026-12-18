`pop_front` removes the first element and returns it. The second node becomes the new head:

```text
before        head -> [ 7 ] -> [ 2 ] -> [ 9 ] -> None
pop_front()   head -> [ 2 ] -> [ 9 ] -> None             returns 7
```

### Your task

Write `pop_front`. The comment in the code says what to do if the list is empty.

In Rust, take the head out of the list first. Then the node is yours, and you can move its `next`
and its `value` out of it. The operator `?` is handy for the empty list: `self.head.take()?` returns
`None` from the method if there is no node.

### Cost

O(1). With `push_front` and `pop_front`, a linked list is a stack.

### In standard libraries

Rust `LinkedList::pop_front` · C++ `std::forward_list::pop_front` (returns nothing)
