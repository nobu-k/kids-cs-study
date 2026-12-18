In an array, you can calculate where an element is. In a linked list you cannot: its node can be
anywhere in the memory. The only way is to start at the head and to follow the links.

```text
get(2)

head -> [ 7 ] -> [ 2 ] -> [ 9 ] -> None
         0        1        2       returns 9
```

### Your task

Write `get`. The comment in the code says what to do if the list is too short.

### Cost

O(n). This is the price for the fast `push_front`. A loop that calls `get(i)` for every position
starts at the head again each time and takes O(n²) in total. Better walk along the list once.

### In standard libraries

Neither Rust nor C++ offers this for linked lists, because it is slow. You would write
`iter().nth(i)` or `std::next(l.begin(), i)`.
