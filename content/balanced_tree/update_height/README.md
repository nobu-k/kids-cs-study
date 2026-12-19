If you insert 1, 2, 3, 4, 5 into a binary search tree, every element ends up on the right side of
the one before. The tree becomes a list, and searching takes O(n).

A **balanced tree** follows one more rule: for every node, the heights of the two sides differ **by
at most one**. If a change breaks this rule, the tree repairs itself.

```text
        4                         5                   1
      /   \                     / \                    \
     2     6                   2   8                    2
    / \   /                   /                           \
   1   3 5                   1                             3

  balanced                  balanced                not balanced: 1 has the
                                                    heights 0 and 2 at its sides
```

This kind is called **AVL tree**. Its height is at most about 1.44 * log n, and searching works as
before.

### Your task

Every node stores the height of its tree. A node without children has the height 1, and an empty
tree has the height 0.

Write `update_height` (`_update_height` in Python), which calculates the height of a node from the
heights of its children. These are up to date already. `height` (`_height`) returns the height of a
child, even if there is none.

The tests write `5(2, 8)` for a 5 with the children 2 and 8. A missing child is a `-`.

### Cost

O(1). Calculating the height from scratch would visit every node below.
