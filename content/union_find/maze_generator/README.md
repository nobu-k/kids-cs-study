All parts of the maze generator are finished. Only one thing is missing: `open_walls` looks at the walls in their order, so you always get the same maze. First, **shuffle** the walls.

Shuffling has to be fair: every order must be equally likely. Think of a hat with notes. Draw one of them, and put it at the end. Then draw from the rest, and so on. The
list itself is the hat: its front part contains what has not been drawn yet.

```text
A B C D       roll(4) = 1: B is drawn, swap it with the last one
A D C | B     roll(3) = 0: A is drawn, swap it with the last one in the hat
C D | A B     …
```

### Your task

Write `shuffle`. `roll(limit)` returns a random number from 0 to `limit - 1`.

The first test draws mazes. With 20 x 10 cells, the program asks 370 times whether there is already a way between two cells. Union-find needs only a few steps for each answer.
