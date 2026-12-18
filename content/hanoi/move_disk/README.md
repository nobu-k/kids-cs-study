### Data structure

Now the choice of the data structure pays off. Taking the top disk from a tower is `pop`, and
putting it on another one is `push` (`append` in Python). Both are O(1), and no other disk is
touched.

```text
[3, 2, 1]  []  []      move from 0 to 2      [3, 2]  []  [1]
```

### Your task

Write `move_disk`. If the move is allowed, it changes the towers and returns true. If not, it
returns false, and the towers stay as they are.

`can_move` from the last section is provided.
