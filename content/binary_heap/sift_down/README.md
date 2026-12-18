The next sections remove or replace the element at the top. Afterwards, the new root may be too
large. It has to sink until the order is right again:

```text
sift_down(0)        7 > 2, swap         7 > 5, swap

      7                   2                   2
    /   \               /   \               /   \
   3     2             3     7             3     5
  / \   /             / \   /             / \   /
 8   4 5             8   4 5             8   4 7
```

With `sift_up`, there was only one parent to compare with. Here there are up to two children. The
element must be swapped with the **smaller** one. In the first step above, 7 is greater than both 3
and 2. If 3 went to the top, it would be above 2, which is wrong.

### Your task

Write `sift_down` (`_sift_down` in Python). It lets the element at a position sink until neither
child is smaller.

Near the end of the array, there may be only a left child, or none at all. Check that a position
exists before you read it.

### Cost

O(log n), because the element sinks one level at a time.
