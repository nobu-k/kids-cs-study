Where is the smallest element of a search tree? You do not have to look at all elements: smaller
ones are always on the left.

```text
            5
          /   \
        2       8          min()     5: go left    2: go left    1: no left child, returns 1
       / \     / \
      1   3   7   9
```

### Your task

Write `min`. The comment in the code says what to do if the tree is empty.

The smallest element does not have to be at the very bottom of the tree. It can have a *right*
child, but no left one.

### Cost

O(h), where h is the height of the tree. A heap knows its smallest element in O(1), but a search
tree also finds all the others.

### In standard libraries

Rust `BTreeSet::first` · C++ `*s.begin()`
