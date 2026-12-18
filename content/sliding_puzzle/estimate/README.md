### Algorithm

A\* is Dijkstra's algorithm with an **estimate**: how many moves are necessary at least? The better
the estimate, the fewer boards the search has to look at. But it must never be *too high*, or the
search might miss the shortest solution.

How do you find such an estimate? Imagine that the rules were **easier**. If the tiles could slide
over each other, every tile would go straight to its place. A tile that is 2 rows and 1 column away
would need 3 moves. With the real rules, it needs at least as many. And a move changes the place of
only one tile, so the distances of all tiles can be added up:

```text
8 1 3       tile       1  2  3  4  5  6  7  8
4   2       distance   1  2  0  0  2  2  0  3     sum: 10
7 6 5
```

This board needs 14 moves in reality. So 10 is not exact, but it is not too high.

### Your task

Write `estimate`. It returns the sum of the distances (rows plus columns) of all tiles from their
places in the solved board. Do not count the gap.

Where does a tile belong? The tile 1 belongs to position 0, the tile 2 to position 1, and so on. The
row of a position is `position / 3` without the remainder, and the column is the remainder.

### Why does the gap not count?

The gap moves in *every* move, together with a tile. If it counted, one move could change the sum by
2, and the estimate could be too high: the board `1 2 3 4 5 6 7 0 8` needs only 1 move.
