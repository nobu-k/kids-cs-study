`sift_down` belongs to a binary heap, in which the smallest number is at the top. The number at
index `i` is too large for its place, and has to move down until it fits. The children of index i
are at 2i + 1 and 2i + 2.

### The method: check the promise after each step

Many data structures make a promise that must always be true. The promise of a heap is: **no child
is smaller than its parent**. If the result is wrong, check the promise after every single step, and
look for the **first** step that breaks it.

```text
          9                         4                        2
        /   \                     /   \                    /   \
       4     2        or         9     2         or       4     9
      / \                       / \                      / \
     7   5                     7   5                    7   5
```

The first picture is the beginning. One of the other two is the situation after one step. Is the
promise kept between the new top and **both** of its children?

### Your task

Find the mistake and correct it.
