When the left side of a node is too high, it has to come up by one level, and the right side has to
go down. This is done by a **rotation**. The left child becomes the new root, and the old root
becomes its right child:

```text
           8                          5
         /   \                      /   \
        5     9        ->          3     8
       / \                              / \
      3   6                            6   9
```

The 6 is the interesting part. The 5 can only have one right child, and that is now the 8. But the 8
has lost its left child, so there is a free place. The 6 fits there: it is greater than 5 and
smaller than 8.

In order, both trees contain 3, 5, 6, 8, 9. A rotation never changes the order, only the heights.

### Your task

Write `rotate_right` (`_rotate_right` in Python). It gets the old root and returns the new one. The
node has a left child, or else there is nothing to rotate.

- Only two links change: the left one of the old root and the right one of the new root. Instead of
  3, 6 and 9 there can be large trees, or nothing at all. They move as a whole.
- Afterwards, update the heights of both nodes. Which one has to be first? The height of a node
  depends on its children.

In Rust, take the child out with `node.left.take().unwrap()`.

### Cost

O(1), no matter how large the tree is.
