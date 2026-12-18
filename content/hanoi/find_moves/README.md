The last section has shown the three parts of the solution:

1. Move the n - 1 smaller disks out of the way.
2. Move the largest disk to the target.
3. Move the n - 1 smaller disks to the target, too.

### Algorithm

The whole tower goes from peg 0 to peg 2. But the smaller tower goes from 0 to 1 in part 1, and from
1 to 2 in part 3. So the function needs to know from where and to where. The third peg, which is
neither the source nor the target, is the **spare** peg.

```text
                             source    target    spare
the whole tower                0         2         1
part 1: the smaller tower      0         1         2
part 3: the smaller tower      1         2         0
```

The hard part is to *trust* the recursion. Do not try to follow all the calls in your head. Assume
that the function works for n - 1 disks, and use it.

### Your task

Write `find_moves`. It returns the list of the moves, in the right order. Each move is a pair
(source, target).

For 0 disks, the list is empty. For 2 disks from 0 to 2, it is (0, 1), (0, 2), (1, 2).

### Cost

O(2^n) for n disks. That cannot be improved, because the list itself has 2^n - 1 moves.
