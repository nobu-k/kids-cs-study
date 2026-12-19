How do 1,000 computers find out that one of them has failed? Nobody has to call all the others. It is enough to **gossip**: in each round, everybody
who knows the news tells one randomly chosen computer.

```text
round 0    1 computer knows it
round 1    2
round 2    4 or a little less, if somebody already knew it
```

### Your task

Write `spread`, for a single round. `informed` is the set of computers that know the news, and `calls[i]` is the computer that computer `i`
calls. Return the set of those who know it after this round.

The first test draws 1,024 computers as cells. Watch how the news spreads, round by round.
