`remove` is slow near the front because it moves all elements after the gap. Often the order of
the elements does not matter. Then there is a shortcut: fill the gap with the **last** element.

```text
index             0   1   2   3
before          [ 7 | 5 | 2 | 9 ]     length 4
swap_remove(1)  [ 7 | 9 | 2 |   ]     length 3, returns 5
```

### Your task

Write `swap_remove`. Only one element moves, so you do not need a loop.

Check that your code also works when the removed element *is* the last one.

### Cost

O(1): the time does not depend on the length of the vector. The price is that the elements
are no longer in their original order.

### In standard libraries

Rust `Vec::swap_remove`. C++ and Python have no such method, but the trick is common there too:
overwrite the element with the last one, then pop.
