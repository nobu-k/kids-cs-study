If two lists are already sorted, they can be combined into one sorted list in a single pass. The
smallest element of all must be at the front of one of them. Take it, and repeat:

```text
this list   other list   result
2, 7, 9     1, 5
2, 7, 9     5            1
7, 9        5            1, 2
7, 9                     1, 2, 5
                         1, 2, 5, 7, 9
```

When one of the lists is empty, the rest of the other one can be attached as a whole.

### Your task

Write `merge`. It moves all nodes of the other list into this one. If two elements are equal, the
one from *this* list goes first.

The nodes are attached at the end of the result, so remember where that is. In Python, it helps to
begin with an extra node whose value does not matter: then there is always a last node to attach to,
and the result begins after the extra one. In Rust, keep a `&mut` reference to the last link.

### Cost

O(n), if n is the number of elements in both lists. With arrays you need a second array for the
result. With lists, the nodes are only linked in a new way.

### In standard libraries

C++ `std::list::merge`, `std::forward_list::merge` · for arrays, Python `heapq.merge` and C++
`std::merge`
