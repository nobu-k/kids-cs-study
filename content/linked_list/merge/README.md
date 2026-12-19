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

`a` and `b` are the first nodes that are left in the two lists. Each node is attached at the end of the result,
so `last` remembers where that is. In Python, it is the last node: at the beginning an extra one, whose value
does not matter. In Rust, it is the last link.

### Cost

O(n), if n is the number of elements in both lists. With arrays you need a second array for the
result. With lists, the nodes are only linked in a new way.

### In standard libraries

C++ `std::list::merge`, `std::forward_list::merge` · for arrays, Python `heapq.merge` and C++
`std::merge`
