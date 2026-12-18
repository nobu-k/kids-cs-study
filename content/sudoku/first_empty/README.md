### Algorithm

The search makes one decision after the other. For each step, it needs a cell that is still empty.
The simplest rule is to take them in the order in which you read a text: the first row from the left
to the right, then the second row, and so on.

There is a second reason for this function: if there is **no** empty cell, the puzzle is solved. So
it also tells the search when to stop.

### Your task

Write `first_empty`. It returns the position of the first empty cell as a pair (row, column), or
`None` if all cells are filled.

### Is this a good rule?

It is a simple one, and it is enough to solve many puzzles. Later, you will write a better one.
