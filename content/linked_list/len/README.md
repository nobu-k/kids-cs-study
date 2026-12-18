The vector and the queue store their length in a field. This list does not. But you can always find
out by walking from node to node until the end, and counting:

```text
head -> [ 7 ] -> [ 2 ] -> [ 9 ] -> None
         1        2        3       the end: the length is 3
```

Walking along a list is the basis for nearly all sections that follow.

### Your task

Write `len` (`__len__` in Python, so that `len(l)` works). Use a variable for the place where you
are, beginning at the head. Do not change the list itself: if you move the *head* forward, you lose
the nodes before it.

In Rust, the variable is a reference to a link, `let mut link = &self.head;`, and `while let
Some(node) = link` ends the loop after the last node.

### Cost

O(n). If the length is needed often, it is better to store it in a field and to update it in each
method, as the linked lists of Rust and C++ do. C++ `std::forward_list` has no `size` at all, so
that nobody uses it by accident.

### In standard libraries

Rust `LinkedList::len` · C++ `std::list::size`
