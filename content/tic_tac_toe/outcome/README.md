How good is a board? When the game is over, this is easy to say. We write 1 if X has won, -1 if O
has won, and 0 for a draw.

### Algorithm

For all other boards, look at the boards after the next move. Assume that you know already how
*they* end. Then you know this one, too:

- If it is **X's turn**, X chooses the move with the **greatest** number.
- If it is **O's turn**, O chooses the move with the **smallest** number.

```text
                O's turn: the smallest is -1
              /            |            \
             0             -1             1
                       O will take
                        this move
```

This is called **minimax**, because the minimum and the maximum take turns. It is recursion once
more. The function calls itself for each next board, and it ends at the leaves of the tree, where
the game is over.

Note what this means: the number is the result if **both** players make no mistakes.

### Your task

Write `outcome`. It returns 1, 0 or -1 for a board:

1. If somebody has won, the result is clear. Check this first, because such a board can still have
   empty cells.
2. If there is no empty cell, it is a draw.
3. Otherwise, calculate the outcomes of all next boards. Return the greatest or the smallest one.

### Cost

The function goes through all games that are possible from this board. From the empty board, there
are 549,946 calls. The tests begin with boards on which some moves have been made. The next section
shows how to do less work.
