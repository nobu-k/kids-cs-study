To add an element at the end, find the last node and link the new one to it:

```text
before         head -> [ 7 ] -> [ 2 ] -> None
push_back(9)   head -> [ 7 ] -> [ 2 ] -> [ 9 ] -> None
```

### Your task

Write `push_back`.

In Python, stop *at* the last node, not after it: the last node is the one whose `next` is `None`.
An empty list has no last node, so it needs its own case.

In Rust there is an elegant way without a special case. Walk with a reference to the *link* instead
of the node: `let mut link = &mut self.head;`. At the end, `link` refers to the link that is `None`,
no matter whether it belongs to a node or to the list. `*link = ...` replaces it.

### Cost

O(n), because you have to walk to the end first. Many linked lists also store a link to the last
node, which makes this O(1). If you need to add many elements here, you could also add them at the
front and reverse the list once, which is one of the next sections.

### In standard libraries

Rust `LinkedList::push_back` · C++ `std::list::push_back`, both O(1)
