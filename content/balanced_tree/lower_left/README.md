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

### Your task

Write `lower_left` (`_lower_left` in Python). It is only called for a node whose left side is two levels higher
than its right side. It returns the root of the repaired tree.

If both sides of the child have the *same* height, one rotation is enough. Using two would be wrong.

### Cost

O(1): at most two rotations.
