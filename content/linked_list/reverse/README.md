To reverse a vector, you swap its elements. In a linked list, the elements can stay in their nodes.
It is enough to turn the links around:

```text
before      head -> [ 7 ] -> [ 2 ] -> [ 9 ] -> None
reverse()   None <- [ 7 ] <- [ 2 ] <- [ 9 ] <- head
```

### Your task

Write `reverse` without creating any nodes.

One way to think about it: there are two lists, the rest of the old one and the reversed one, which
is empty at first. Take the first node off the old list and put it in front of the reversed one,
until the old list is empty.

```text
old           reversed
7, 2, 9
2, 9          7
9             2, 7
              9, 2, 7
```

When you change the `next` of a node, you lose the way to the rest of the old list. So remember that
first.

### Cost

O(n) time, and no additional memory except for a few variables.

### In standard libraries

C++ `std::list::reverse`, `std::forward_list::reverse`
