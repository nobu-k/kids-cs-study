It is easiest to agree if one computer is the **leader**. But what if it fails? Then the others choose a new one. A computer that hears nothing from the leader
starts an election with a new number, and asks all others for their votes. Who gets the votes of more than half becomes the leader.

The whole method is called *Raft*. Its safety depends on the rules for giving a vote:

- An election with an **older** number is over: no.
- In each election, a computer has only **one** vote. The first one who asks gets it.
- If the same one asks again, the answer stays yes. (The first answer may have been lost.)

### Your task

Write `give_vote`. `self.election` is the newest election that this computer has heard of, and `self.vote` whom it has voted for in it.
