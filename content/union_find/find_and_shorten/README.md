After `find` has walked up a long way, it knows the root for *every* element on this way. It would
be a pity to forget that. So let all of them point to the root directly. The next search for any of
them takes a single step. This is called **path compression**.

```text
     1                           1
     |                         / | \
     2                        2  3  4
     |       find(4)
     3        --->
     |
     4
```

### Your task

Write `find_and_shorten`. It returns the root, like `find`. And it changes the parent of each
element on the way to the root.

### Cost

Together with `union_by_size`, the trees become so flat that a call takes practically constant time.
In theory, the number of steps grows with n, but so slowly that it stays below 5 for every n that
fits into this universe.
