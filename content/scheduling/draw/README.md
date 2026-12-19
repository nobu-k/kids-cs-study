There is a scheduler with only five lines, and it is fair, too: each task gets **tickets**, and before each turn, one ticket is drawn.

```text
task       0        1      2
tickets    5        2      3
numbers    0 - 4    5, 6   7 - 9         the number 6 is drawn: task 1
```

Task 0 has half of all tickets, so it gets half of the time, in the long run. Nobody starves, because everybody has a chance in each round. And no one has
to remember who had how much.

### Your task

Write `draw`. `number` is a random number, smaller than the number of all tickets. Return the task to which this ticket belongs.

### Other uses

You have seen the same trick in the language model, which draws the next word. And a game draws its treasure like this.
