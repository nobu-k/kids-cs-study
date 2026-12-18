In an array, the elements behind the new one have to move. In a linked list, only one link changes,
and the new node gets one:

```text
before         head -> [ 7 ] -> [ 2 ] -> [ 9 ] -> None
insert(2, 5)   head -> [ 7 ] -> [ 2 ] -> [ 5 ] -> [ 9 ] -> None
position                 0        1        2        3
```

### Your task

Write `insert`. The position may be equal to the length: then the new element goes to the end.

Python: find the node *before* the position. The link from this node changes. At position 0 there is
no such node, and the head changes instead.

Rust: walk with a reference to the link again, as in `push_back`. Then position 0 is not special. At
the right link, `take()` gives you the rest of the list, which belongs behind the new node.
`link.as_mut()` gets you from a link to its node.

Take care not to lose the rest of the list: if you change the link first, nothing points to the
following nodes anymore.

### Cost

The insertion itself is O(1), but finding the position is O(n). A linked list pays off when you
already are at the right place, e.g. while you walk along it.

### In standard libraries

Rust has it only in the unstable `Cursor` API · C++ `std::list::insert`,
`std::forward_list::insert_after`
