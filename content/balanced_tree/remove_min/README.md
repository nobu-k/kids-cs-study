Removing an element can break the balance as well. This time no side gets too high, but the other
one gets too low, which is the same thing for `rebalance`:

```text
remove_min()

      2                  2                        4
    /   \                  \                    /   \
   1     4        ->         4        ->        2     5
        / \                 / \                  \
       3   5               3   5                  3

                   the sides of 2 have       after the rotation
                   the heights 0 and 2
```

### Your task

`remove_min` is provided. It calls `take_min` (`_take_min` in Python), and this is the method to
write. It removes the smallest element of the tree below a node, and returns the element and the
root of the tree that remains.

The smallest element is as far left as possible. The right child of its node takes its place. Every
node on the way back to the root has to be rebalanced.

### Cost

O(log n)

### In standard libraries

Rust `BTreeSet::pop_first` · C++ `s.erase(s.begin())`
