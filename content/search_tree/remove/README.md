`remove_root` can remove the element at the root of a tree. Every element is the root of some **subtree**. So
find the element, as in `insert`, and remove it there:

```text
remove(2)

         5                          5
       /   \                      /   \
     2       8        ->        3       8         2 is the root of the left subtree:
    / \     / \                /       / \        remove_root returns its new root, 3
   1   3   7   9              1       7   9
```

What `remove_root` returns takes the place of the subtree. If the subtree was the left child of a node, the
result becomes the new left child.

### Your task

`remove` is provided. It calls `remove_from` (`_remove_from` in Python), and this is the method to
write. Like `insert_into`, it returns the root of the changed tree. If the element is not in the
tree, nothing changes.

### Cost

O(h), where h is the height of the tree.

### In standard libraries

Rust `BTreeSet::remove` · C++ `std::set::erase`
