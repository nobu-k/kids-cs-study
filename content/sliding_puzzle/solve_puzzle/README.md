Two things are left: refuse boards that have no solution, and turn the result of the search into a
list of boards.

You know the second part from the maze. Begin at the solved board, follow the previous boards until
there is none, and turn the list around.

### Your task

Write `solve_puzzle`. It returns the boards from the given one to the solved one, including both.
The number of moves must be as small as possible. If there is no solution, it returns `None`.

Use `can_be_solved` and `explore` from the earlier sections. The output of the tests shows the
solution of the board from the beginning of this chapter.

### Looking back

The model was the decisive step: a node is a whole *situation*, and an edge is a *move*. Many
puzzles can be solved like that, for example measuring water with two jugs, or bringing a wolf, a
goat and a cabbage across a river. For a new puzzle, you have to write only two functions: the one
for the next situations, and the one for the estimate. If you do not know a good estimate, use
breadth-first search.

But the method has limits. The larger version of this puzzle with 15 tiles has more than
10,000,000,000,000 boards. For that, you need a better estimate, and a search that uses less memory.
