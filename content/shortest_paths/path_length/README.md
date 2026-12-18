Breadth-first search finds the way with the fewest steps. But roads have different lengths, flights
have different prices, and some streets are slower than others. In a **weighted graph**, every edge
has a number that says what it costs to use it:

```text
            4
      0 ---------> 1        way          length
      |         /^ |        0, 1, 3      4 + 5     =  9
    1 |     2 /    | 5      0, 2, 3      1 + 8     =  9
      |     /      |        0, 2, 1, 3   1 + 2 + 5 =  8
      v   /        v
      2 ---------> 3
            8
```

The shortest way from 0 to 3 is the one with the *most* steps. This topic is about finding it
without trying all possibilities.

### Your task

Write `path_length`. It returns the length of a given way: the sum of the weights of its edges. The
way is a list of nodes.

`weight` (`_weight` in Python) is provided. It returns the weight of the edge between two nodes, or
`None` if there is no such edge. If an edge of the way is missing, return `None`, too.

How many edges does a way with k nodes have? A way that consists of one node has the length 0.
