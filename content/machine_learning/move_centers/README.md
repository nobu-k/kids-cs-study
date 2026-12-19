The centers are at arbitrary places. How do they find the groups? By repeating two steps:

1. Each point chooses its nearest center.
2. Each center **moves** to the middle of its points: the average of their x and of their y values.

```text
points of center 0:   (1, 1)  (3, 1)  (2, 4)        it moves to (2, 2)
```

### Your task

Write `move_centers`. It returns the list of the new centers, for a single round.

The first test repeats it, and shows each round. The white dots are the centers.
