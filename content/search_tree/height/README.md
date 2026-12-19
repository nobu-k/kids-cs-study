Searching and inserting go down one level at a time. So the **height** of a tree, the number of its
levels, determines how fast it is. The same elements can be in trees of very different heights:

```text
        2              1
      /   \              \
     1     3               2
                             \
                               3

     height 2          height 3
```

The tree on the right is the result of inserting 1, 2 and 3 in this order. It is nothing but a
linked list, and as slow as one.

### Your task

`height` is provided. It calls `height_of` (`_height_of` in Python) for the whole tree, and this is
the method to write.

An empty tree has the height 0. Any other tree has one level more than the higher one of its two
sides.

### Cost

O(n), because all nodes have to be visited.

### How high is a tree?

With n elements, the height is at least about log n and at most n. If the elements are inserted in
random order, it is usually not more than two or three times the minimum. But sorted input is common
in practice, and it leads to the worst case. *Balanced* trees, which are a topic of their own,
rearrange their nodes to avoid that.

Press **Measure** to see the difference between random and sorted input.
