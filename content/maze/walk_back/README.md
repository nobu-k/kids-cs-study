The search has remembered for each cell from where it was found. That does not look like a way yet.
From the start, you cannot see which direction leads to the goal. But from the goal, there is no
choice at all: every cell has only *one* previous cell.

```text
#######        cell      previous
#S<<# #        (4, 5)    (3, 5)
# #^# #        (3, 5)    (3, 4)
# #^<<#        (3, 4)    (3, 3)
# ###G#        ...
#######        (1, 2)    (1, 1)
               (1, 1)    None
```

### Algorithm

Begin at the goal and follow the previous cells until there is none. This gives the way in the wrong
direction, so turn it around at the end.

### Your task

Write `walk_back`. It gets the hash map from `explore` and returns the list of the cells from the
start to the goal, including both. If the goal has not been found, there is no way, and the result
is `None`.

### Cost

O(k) for a way with k cells.
