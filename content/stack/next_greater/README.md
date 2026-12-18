Given the temperatures of several days, what is the next higher temperature after each day?

```text
numbers        [ 20 | 18 | 15 | 19 | 23 | 21 ]
next_greater   [ 23 | 19 | 19 | 23 |  - |  - ]
```

The obvious way is to search forward from every position. That takes O(n²) if the numbers keep
falling. A stack can do it in a single pass.

The trick is to turn the question around. Put each position on the stack until its answer is
known. When you reach a new number, it is the answer for all positions on top of the stack
whose number is smaller. They leave the stack, and the new position goes on top:

```text
number   waiting numbers before   gets its answer
20
18       20
15       20 18
19       20 18 15                 15 and 18
23       20 19                    19 and 20
21       23
```

Those who wait always get smaller towards the top. So as soon as the number on top is not
smaller than the new one, none of the others is either.

### Your task

Write `next_greater`. Put the *positions* on the stack, not the numbers, because you need to know
where to store the answer. Positions that still wait at the end have no greater number after
them; their answer is `None`.

### Cost

O(n). There is a loop within a loop, but every position goes on the stack only once and leaves
it at most once. A test with many numbers checks that your code is fast enough.
