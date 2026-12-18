If the *right* side is too high, everything works the other way around. The right child becomes the
new root, and the old root becomes its left child:

```text
        3                              6
      /   \                          /   \
     2     6           ->           3     8
          / \                      / \
         5   8                    2   5
```

This time the 5 moves: it was the left child of the 6 and becomes the right child of the 3.

`rotate_left` is the opposite of `rotate_right`. One after the other, they give you the tree you had
before.

### Your task

Write `rotate_left` (`_rotate_left` in Python). It gets the old root, which has a right child, and
returns the new one. As before, update the heights of both nodes.

### Cost

O(1)
