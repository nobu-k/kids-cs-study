You can now say for each board how the game will end. So choosing a move is easy: look at all next
boards, and take the one with the best outcome. For X, this is the greatest number, and for O the
smallest one.

### Your task

Write `best_move`. It returns the board after the best move of the player whose turn it is. The game
is not over yet, so there is at least one move. If several moves are equally good, any of them is
right.

Use `next_boards` and `outcome_with_memory` from the earlier sections. Create one empty memory, and
use it for all next boards.

One of the tests lets your function play against **every possible opponent**, and checks that it
never loses. Another one lets it play against itself and prints the game.

### Looking back

The computer plays perfectly, and yet nobody has told it a single trick. It does not know that the
center is a good cell. It just looks at all games until the end.

That works because tic-tac-toe is small. Chess has far more boards than a computer can ever look at.
Chess programs use the same idea, but they stop after some moves and *estimate* how good the board
is. You know this trick from A\*: if you cannot calculate something, a good estimate helps.
