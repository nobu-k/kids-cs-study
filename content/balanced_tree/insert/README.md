Now all the parts come together. A new element is added as in any binary search tree: go down to the
free place and create a node there. But on the way back up, every node that was passed gets
rebalanced:

```text
insert(3)

    1                1                      2
      \                \                   /   \
       2      ->        2        ->       1     3
                          \
                           3

               the sides of 1 have      after the rotation
               the heights 0 and 2
```

With recursion, the way back is there for free: after the recursive call, the child is finished, and
the node itself is next.

### Your task

`insert` is provided. It calls `insert_into` (`_insert_into` in Python), and this is the method to
write. It adds an element to the tree below a node and returns the root of the changed tree.

It is the same method as in the binary search tree, with one difference: at the end, call
`rebalance` (`_rebalance`) and return what it returns. A new node has the height 1.

### Cost

O(log n), guaranteed. Try it in your head: the elements 1 to 7 in ascending order give a perfect
tree now, not a list.

Press **Measure** to compare this with a tree that is not rebalanced.

### In standard libraries

Rust `BTreeSet::insert` · C++ `std::set::insert`. C++ uses *red-black trees*, which are balanced a
bit less strictly. Rust uses *B-trees*, whose nodes have many elements each. The idea is the same:
repair the tree after each change, on the way back to the root.
