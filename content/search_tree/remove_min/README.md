Removing an element is the most difficult operation of a search tree. This section covers the
simplest case: the smallest element. It has no left child, but it may have a right one, which must
not get lost:

```text
         5                         5
       /   \                     /   \
     1       8        ->        3     8
      \                        /
       3                      2
      /
     2

remove_min() returns 1
```

The right child of the removed node simply takes its place. Everything there is smaller than 5, so
the order is still right.

### Your task

`remove_min` is provided. It calls `take_min` (`_take_min` in Python), and this is the method to
write. It removes the smallest element of the tree below a node and returns two things: the element,
and the root of the tree that remains.

- If the node has no left child, its own element is the smallest. What remains?
- Otherwise the smallest element is on the left side. Take it from there. What remains on the left
  side is the new left child, and the node is still the root.

### Cost

O(h), where h is the height of the tree.

### In standard libraries

Rust `BTreeSet::pop_first` · C++ `s.erase(s.begin())`
