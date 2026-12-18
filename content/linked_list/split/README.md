The last three sections build a sorting method for linked lists. The first step is to cut a list
into two halves:

```text
before     head -> [ 7 ] -> [ 2 ] -> [ 9 ] -> [ 5 ] -> [ 1 ] -> None
split()    head -> [ 7 ] -> [ 2 ] -> [ 9 ] -> None
returned   head -> [ 5 ] -> [ 1 ] -> None
```

If the number of elements is odd, the first half is the longer one.

### Your task

Write `split`. It keeps the first half in the list and returns the second half as a new list. No
nodes are created or copied: a single link is cut.

There are two ways to find the middle:

- Determine the length first, then walk half of it.
- Walk with two variables at the same time, where one takes two steps while the other takes one.
  When the fast one is at the end, the slow one is in the middle. This trick is popular in job
  interviews.

In Rust, take the first way and walk with a reference to the link, as in `insert`.

### Cost

O(n)

### In standard libraries

Rust `LinkedList::split_off` · C++ `std::list::splice`
