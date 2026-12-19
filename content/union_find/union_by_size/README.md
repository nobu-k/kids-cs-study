`find` needs one step for each level of the tree. With bad luck, `union` produces a tree that is
just a long chain. Then `find` is as slow as a search through a linked list:

```text
union(1, 0)   union(2, 1)   union(3, 2)   ...        3 - 2 - 1 - 0
```

It helps to think about which root should be the new one. All elements of the tree that is attached
get one step further away from the root. So attach the **smaller** tree to the larger one. Then
fewer elements are affected.

### How low do the trees stay?

An element gets one step further away only if its group is united with one that is at least as
large. So each time, its group at least doubles. With 1,000,000 elements, that can happen at most 19
times, so no element is ever more than 19 steps from its root.

### Your task

Write `union_by_size`. There is a second list now: `sizes[root]` is the number of elements in the
tree with this root. For elements that are not roots, the value has no meaning.

- Attach the root of the smaller tree to the root of the larger one. If both have the same size,
  attach the root of `b` to the root of `a`.
- Update the size of the new root.
- As before, return whether the groups were different.
