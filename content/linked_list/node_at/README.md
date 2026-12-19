The next two sections insert and remove elements at any position. Both have to walk to the right place first. Write
this walk once, as a method of its own.

```text
position          0        1        2

head -> [ 7 ] -> [ 2 ] -> [ 9 ] -> None
     ^        ^        ^        ^
link 0        1        2        3
```

### Your task

The two languages need something different:

**Python:** write `_node_at`. It returns the **node** at the position, or `None` if the list is too short. The
methods will ask for the node *before* the place that changes, because it has the link to this place.

**Rust:** write `link_at`. It returns the **link** that leads to the position, so that the caller can change it:
the head for position 0, and the `next` of the node before it otherwise, as in `push_back`. The link behind the
last node exists, too; it is `None`. If the position is even greater, the method panics.

In contrast to `get`, the result is not the element, but a place in the list.

### Cost

O(n), like every walk along a list.
