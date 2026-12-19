Your screen is flat. How can it show a room? Besides `x` and `y`, each point now has a `z`: its distance from you, into the screen. What is far
away looks smaller, so `x` and `y` are **divided by z**:

```text
screen x = zoom · x / z
screen y = zoom · y / z
```

Two posts with the same height, one at the distance 2 and the other at 4: the second one is only half as high on the screen. Painters discovered
this 600 years ago.

### Your task

Write `project`. It returns the position on the screen. `z` is always greater than 0.

The first test turns a cube. You have written every part of it.
