The last operation that changes the tree. `remove_root` (`_remove_root` in Python) fills the gap as in the
binary search tree: if the node has two children, the smallest element of its right side takes the place of the
removed one. Then the *right side* gets lower, so the node itself may need a rotation:

```text
remove(5)

         5                    7                      3
       /   \                /                      /   \
      3     7      ->      3            ->        2     7
     / \                  / \                          /
    2   4                2   4                        4
```

### Your task

`remove` is provided. It calls `remove_from` (`_remove_from` in Python), and this is the method to
write. It returns the root of the changed tree. If the element is not in the tree, nothing changes.

Find the element, and let `remove_root` fill the gap. All nodes on the way from the changed place back to the
root have to be rebalanced, including the one whose element was replaced. Where is the right place for this in
your method?

### Cost

O(log n). In contrast to `insert`, several nodes on the way may need a rotation, but there are only
O(log n) of them.

### In standard libraries

Rust `BTreeSet::remove` · C++ `std::set::erase`
