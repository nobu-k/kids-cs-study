A binary search tree is fast as long as it is low. But if you insert 1, 2, 3, 4, 5 in this order,
every element ends up on the right side of the one before. The tree becomes a list, and searching
takes O(n).

A **balanced tree** prevents that. It follows one more rule: for every node, the heights of the two
sides differ **by at most one**. If a change breaks this rule, the tree repairs itself at once.

```text
        4                         5                   1
      /   \                     / \                    \
     2     6                   2   8                    2
    / \   /                   /                           \
   1   3 5                   1                             3

  balanced                  balanced                not balanced: 1 has the
                                                    heights 0 and 2 at its sides
```

This kind of tree is called an **AVL tree**, after its inventors Adelson-Velsky and Landis. Its
height is never more than about 1.44 * log n. Searching works exactly as in any other binary search
tree, so this topic is only about the changes.

### Your task

To check the rule quickly, every node stores the height of the tree below it, including itself. A
node without children has the height 1, and an empty tree has the height 0.

Write `update_height` (`_update_height` in Python), which calculates the height of a node from the
heights of its children. The children are up to date already, so do not go any deeper. `height`
(`_height`) returns the height of a child, even if there is none.

The tests write trees in a single line: `5(2, 8)` is a 5 with the children 2 and 8. A child that is
missing is written as `-`.

### Cost

O(1). Calculating the height from scratch would visit every node below.
