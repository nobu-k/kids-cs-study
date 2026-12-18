A new element belongs to the place where a search for it ends without success. There, it becomes a
new node without children:

```text
insert(6)

       5                  5
     /   \              /   \
    2     8     ->     2     8
         /                  /
        7                  7
                          /
                         6
```

### Your task

`insert` is provided. It calls `insert_into` (`_insert_into` in Python) for the whole tree, and this
is the method to write. It adds the element to the tree below a node and returns the **root of the
changed tree**:

- If the tree is empty, the new node is the whole tree.
- If the element belongs to the left side, insert it into the *left tree*, in the same way. The
  result is the new left child.
- The right side works the same.
- If the element is there already, nothing changes.

Usually the returned root is the node that the method was called with. Only an empty tree gets a new
root. It may seem odd to store the same child again, but this pattern makes removing elements much
easier later.

In Rust, the method receives the tree itself, not a reference. `let Some(mut node) = link else { ...
};` deals with the empty tree. `node.left.take()` moves the left tree out, so that you can pass it
on.

### Cost

O(h), where h is the height of the tree.

### In standard libraries

Rust `BTreeSet::insert` · C++ `std::set::insert`
