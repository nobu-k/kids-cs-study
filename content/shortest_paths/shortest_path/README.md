`dijkstra` says how long the shortest way is. A navigation system also has to say where to go. The
trick is the same as with breadth-first search: remember for each node the **previous** one on its
way.

```text
            4
      0 ---------> 1        node        0     1  2  3
      |         /^ |        distance    0     3  1  8
    1 |     2 /    | 5      previous    None  2  0  1
      |     /      |
      v   /        v        the way to 3, backwards:  3, 1, 2, 0
      2 ---------> 3
            8
```

There is one difference. In breadth-first search, the previous node never changes. Here, a better
way can be found later. At first, the 1 was reached from 0. Later, the way through 2 turned out to
be shorter, so its previous node had to change, too.

### Your task

`shortest_path` is provided. It goes from the goal back to the start, as in the topic about graph
search. The method to write is `previous_nodes` (`_previous_nodes` in Python), which returns the
list of the previous nodes.

The algorithm of the last section is there already, with a list `previous` that is never filled in. A
single line is missing. Where exactly does a node get a new previous one?

### Cost

O(e * log e) for e edges, as before.
