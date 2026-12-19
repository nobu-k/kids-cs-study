To delete an element, you first have to find it, as always. This section is about what comes after that: how to
remove the element at the **root** of a tree. It depends on the children of the node:

**None or one child:** the child, if there is one, takes the place of the node. You know this from
`remove_min`.

**Two children:** only one of them could take the place, and the other one would be left over. So
the *node* stays, and only its element is replaced. Which one fits? It must be greater than
everything on the left side and smaller than the rest of the right side. This is the **smallest
element of the right side**:

```text
the element 5 is removed

         5                         7
       /   \                     /   \
     2       8        ->       2       8
    / \     / \               / \       \
   1   3   7   9             1   3       9
```

### Your task

Write `remove_root` (`_remove_root` in Python). It returns the root of the tree that remains, which can be
empty.

For the case with two children, use `take_min` (`_take_min` in Python) from the section about
`remove_min`. It returns the smallest element and what remains of the right side: exactly the two
things you need.

In Rust, `match (node.left.take(), node.right.take())` lets you distinguish the cases.

### Cost

O(h), where h is the height of the tree.
