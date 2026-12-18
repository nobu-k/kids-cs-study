In a sorted array, binary search finds an element quickly. But inserting one is slow, because all
elements behind it have to move. In a linked list, inserting is easy, but searching is slow. A
**binary search tree** combines the advantages of both.

A tree consists of nodes, like a linked list. But each node has links to up to *two* others, its
**children**. The node at the top is the **root**. For every node:

- all elements on its **left** side are smaller;
- all elements on its **right** side are greater.

```text
            5
          /   \
        2       8
       / \     / \
      1   3   7   9
```

Each child is the root of a smaller tree, to which the same rule applies. This is why many methods
for trees are short.

### Your task

Write `contains`, which returns whether an element is in the tree. Begin at the root. At each node,
you know on which side the element must be, so you can ignore the other side completely:

```text
contains(7)     5: go right     8: go left     7: found
contains(4)     5: go left      2: go right    3: go right     nothing there: not found
```

In Rust, `value.cmp(&node.value)` compares two elements and returns `Ordering::Less`,
`Ordering::Equal` or `Ordering::Greater`.

The tests write trees in a single line. The tree above is `5(2(1, 3), 8(7, 9))`. A child that is
missing is written as `-`.

### Cost

O(h), where h is the height of the tree. If the tree is bushy, like the one above, its height is
about log n: a million elements need only 20 levels.

### In standard libraries

Rust `BTreeSet::contains` · C++ `std::set::contains` · Python has no search tree
