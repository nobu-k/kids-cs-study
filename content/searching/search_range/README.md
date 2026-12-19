Binary search looks at the middle, ignores one half, and then does **the same** with the other half. A
problem that becomes a smaller problem of the same kind: you know this from the topic Recursion.

```text
numbers = [ 1 | 2 | 4 | 5 | 7 | 9 | 12 ]

search_range(numbers, 9, 0, 7)           the middle is 5: too small
    search_range(numbers, 9, 4, 7)       the middle is 9: found at position 5
```

### Your task

`search` is provided. It calls `search_range` for the whole list, and this is the function to write,
without a loop. It searches the positions from `low` up to, but not including, `high`.

Recursion needs an easy case. Which part is so short that you know the answer at once? And do not
forget to **return** what the other call has found.

### Loop or recursion?

Both take O(log n) steps. The loop is a little faster, because no calls have to wait for each other. But
some algorithms have to go on with **both** halves, such as the fast sorting methods in the next topic.
With recursion, that is just a second call. With a loop, it is hard.
