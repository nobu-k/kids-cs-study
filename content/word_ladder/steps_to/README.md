In the maze, the search began at the start and remembered the previous cell. Here is a different
way, which is just as good.

### Algorithm

Begin the search at the **goal**, and write down for each word how many steps it is away from it:

```text
warm: 0
ward: 1    warp: 1
card: 2    word: 2    hard: 2    harp: 2
cord: 3    ...
cold: 4    ...
```

That is breadth-first search again. Edges have no direction here: if you can get from `ward` to
`warm`, you can get back, too. So the number of steps to the goal is the same as the number of steps
from the goal.

In the next section, these numbers will show the way, like signs on which you can read "4 steps to
warm".

### Your task

Write `steps_to`. It returns a hash map (a `dict` in Python) with the number of steps for each word
from which the goal can be reached. For the goal itself, the number is 0.

`neighbors` from the last section is provided.
