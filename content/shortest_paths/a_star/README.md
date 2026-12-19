From Paris to Berlin, Dijkstra's algorithm spreads in all directions, and visits Bordeaux first. On
a map, you see that this is the wrong direction. **A\*** (say "A star") uses such knowledge.

It needs an **estimate** for each node: how far is it to the goal at least? On a map, this can be
the distance as the crow flies. Then it takes the node for which the whole way seems to be the
shortest:

```text
distance from the start  +  estimate to the goal
```

On this grid, every step costs 1. The estimate is the number of steps to G if there were no
obstacles:

```text
. . . . . . .       Dijkstra: visits nearly everything around S
. . S . . G .
. . . . . . .       A*: S, then the two nodes between S and G, then G
```

A step towards G makes the distance greater by 1 and the estimate smaller by 1, so the sum stays the
same. A step in the wrong direction makes the sum greater by 2, and this node has to wait.

### Your task

`a_star` begins as a copy of `distance_to`. Change the numbers in the heap: they should be the distance
*plus the estimate* of the node. The distances themselves stay as they are.

### When is the result right?

The estimate must never be too high, or the search might avoid the best way. If all estimates are 0, A\*
does the same as Dijkstra's algorithm.

### Where it is used

In computer games, when a figure has to find its way around obstacles.
