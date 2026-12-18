The last operation that changes the tree. As in the binary search tree, there are two cases:

- **None or one child:** the child, if there is one, takes the place of the node.
- **Two children:** the node stays, but its element is replaced by the smallest one of the right
  side.

In the second case, the *right side* gets lower, so the node itself may need a rotation:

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

`take_min` (`_take_min` in Python) removes the smallest element of a tree and keeps it balanced.
What is left for you is to rebalance the nodes on the way from the changed place back to the root,
including the one whose element was replaced.

### Cost

O(log n). In contrast to `insert`, several nodes on the way may need a rotation, but there are only
O(log n) of them.

### In standard libraries

Rust `BTreeSet::remove` · C++ `std::set::erase`
