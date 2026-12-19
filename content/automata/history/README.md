How long can a machine with four states and an empty tape work before it stops? The answer is a famous riddle, the **busy
beaver**. With four states, the champion needs 107 steps. With five states it is 47,176,870, and it took until 2024 to prove
that. With six states, nobody knows, and the number is too large to be written down.

### Your task

Write `history`. It runs a machine in the state `"A"` with an empty tape until it stops, and returns the tape **after each
step**: a list with the symbols from position `-size` to `size`.

The test draws the champion's tape. Each row is a step.
