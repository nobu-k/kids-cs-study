To remove a node, let the link *before* it point to the node *after* it. Nobody can reach the
removed node then:

```text
position                 0        1        2
before         head -> [ 7 ] -> [ 2 ] -> [ 9 ] -> None
remove(1)      head -> [ 7 ] ----------> [ 9 ] -> None      returns 2
```

### Your task

Write `remove`. It also returns the element. It is closely related to `insert`: in Python you need
the node before the position, and in Rust the link to the node. In Python, position 0 is done already: that is
`pop_front`.

Is there a node at the position at all? When you are at the node before it, its `next` may be
`None`.

### Cost

O(n) to find the position, and O(1) to remove the node.

### In standard libraries

Rust has it only in the unstable `Cursor` API · C++ `std::list::erase`,
`std::forward_list::erase_after`
