`push` adds an element at the end. `insert` adds one at any position. The elements from that
position on move one slot to the right:

```text
index           0   1   2   3
before        [ 7 | 2 | 9 |   ]     length 3
insert(1, 5)  [ 7 | 5 | 2 | 9 ]     length 4
```

### Your task

Write `insert`. The check of the index is provided. The index may be equal to the length:
then the new element goes to the end, like with `push`.

Think about the **order** in which you move the elements. If you start with the leftmost
one, you overwrite its right neighbour before you have moved that one.

As in `push`, call `grow` if all slots are in use.

### Cost

Inserting at the front moves every element, so the time grows with the length of the vector:
O(n). The closer to the end, the fewer elements have to move.

### In standard libraries

Rust `Vec::insert` · C++ `insert` · Python `insert`
