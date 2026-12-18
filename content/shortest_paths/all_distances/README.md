Road atlases have a table with the distances between all large cities. You could run one of the
previous algorithms once for every city. The **Floyd-Warshall algorithm** calculates the whole table
at once, and it is surprisingly short.

At first, the table contains only the edges. Then one node after the other is allowed as a
**stopover**. For each pair of nodes a and b, the question is: is it shorter to go from a to the
stopover and from there to b?

```text
            4               only edges            stopover 2
      0 ---------> 1           0  1  2  3            0  1  2  3
      |         /^ |        0  0  4  1  -         0  0  3  1  8
    1 |     2 /    | 5      1  -  0  -  5         1  -  0  -  5
      |     /      |        2  -  2  0  8         2  -  2  0  7
      v   /        v        3  -  -  -  0         3  -  -  -  0
      2 ---------> 3
            8               on the right, the stopovers 0 and 1 have been
                            allowed before: the way from 2 to 3 through 1
                            has the length 7
```

When all nodes are allowed as stopovers, the table contains the lengths of the shortest ways. The
two parts of a way can have stopovers themselves; they were found in earlier rounds.

### Your task

`all_distances` is provided. It creates the table with the edges, in which an entry is `None` if no
way is known, and calls `allow_stopovers` (`_allow_stopovers` in Python). This is the method to
write: it improves the table with three loops.

The order of the loops matters. The **stopover** must be in the outermost loop: one round for each
stopover, and in each round all pairs.

### Cost

O(n³) time and O(n²) memory for n nodes. Negative weights are no problem, as long as there is no
negative cycle. For large graphs with few edges, it is faster to run Dijkstra's algorithm once for
each node.
