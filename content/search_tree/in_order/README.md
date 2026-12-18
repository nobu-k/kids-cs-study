A search tree knows the order of its elements. To list them in ascending order, take for each node:

1. everything on its left side, because it is smaller;
2. the node itself;
3. everything on its right side, because it is greater.

```text
         5
       /   \
     2       8          in_order()     1, 2, 3, 5, 8, 9
    / \       \
   1   3       9
```

How do you list "everything on the left side"? It is a tree, too, so in the same way.

### Your task

`in_order` is provided. It creates an empty list and calls `visit` (`_visit` in Python), and this is
the method to write. It appends the elements of the tree below a node to the list. An empty tree has
no elements.

Try to write this without recursion, and you will see how much work recursion does for you. It
remembers all the nodes whose right side has not been visited yet. Without it, you would need a
stack.

### Cost

O(n): each node is visited once. If you insert n elements into a tree and list them afterwards, you
have sorted them.

### In standard libraries

Rust `BTreeSet::iter` and C++ `std::set` iterate in this order
