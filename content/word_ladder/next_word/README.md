`steps_to` has given every word a sign with its number of steps to the goal. So you know the way from
everywhere: always go to a neighbor with a **smaller** number.

```text
                    /  bold (5)
cold (4)  ->  look at  cord (3)     cord is closer to the goal, so go there
                    \  gold (5)
```

Can you get stuck? No. If a word is 4 steps away from the goal, then the next word on its shortest
way is 3 steps away. So there is always a neighbor with a smaller number, until you arrive.

### Your task

Write `next_word`. It returns a neighbor that is one step closer to the goal. If there are several, any of them
is right. Only the goal itself has no such neighbor. Return `None` then.
