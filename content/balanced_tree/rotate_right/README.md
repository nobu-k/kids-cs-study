When the left side of a node is too high, a **rotation** brings it up by one level. The left child
becomes the new root, and the old root becomes its right child:

```text
           8                          5
         /   \                      /   \
        5     9        ->          3     8
       / \                              / \
      3   6                            6   9
```

The 8 has lost its left child, and the 5 can have only one right child. So the 6 moves to the free
place. It fits there: it is greater than 5 and smaller than 8.

In order, both trees contain 3, 5, 6, 8, 9. A rotation never changes the order, only the heights.

### Your task

Write `rotate_right` (`_rotate_right` in Python). It gets the old root and returns the new one. The
node has a left child, or else there is nothing to rotate.

- Only two links change: the left one of the old root and the right one of the new root. 3, 6 and 9
  can be whole trees, or nothing at all.
- Then update both heights. Which one has to be first?

In Rust, take the child out with `node.left.take().unwrap()`.

### Cost

O(1), no matter how large the tree is.
