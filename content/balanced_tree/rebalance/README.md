After a change, the sides of a node can differ by two levels. Suppose the **left** side is too high.
Usually, a single rotation to the right repairs that:

```text
         8
        /                    5
       5         ->        /   \
      /                   3     8
     3
```

But if the *inner* side of the child is the higher one, the rotation does not help. The inner part
only moves to the other side, and stays as deep as before:

```text
       8                 5
      /                    \
     5           ->          8          still not balanced
      \                     /
       6                   6
```

In this case, rotate the **child** first, in the other direction. Then the outer side is the higher
one, and the rotation from above works:

```text
       8                  8
      /                  /                  6
     5         ->       6         ->      /   \
      \                /                  5     8
       6              5

          child to the left     node to the right
```

If the right side is too high, it is the mirror image.

### Your task

Write `rebalance` (`_rebalance` in Python). It is called when something below a node has changed,
and it returns the root of the repaired tree:

1. Update the height of the node.
2. If the left side is more than one level higher than the right one: rotate the left child to the
   left if its right side is higher than its left side. Then rotate the node to the right.
3. The same for the right side, the other way around.
4. If the node is balanced, return it as it is.

If both sides of the child have the *same* height, one rotation is enough. Using two would be wrong.

### Cost

O(1): at most two rotations.
