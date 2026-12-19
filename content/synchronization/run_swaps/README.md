Two threads that count together lose numbers, as you know from the topic Threads. A lock helps, but it makes others wait. Processors have a special instruction for this:
**compare and swap**.

```text
"If the counter is still 5, make it 6. Otherwise, do nothing, and tell me."
```

A thread reads the value, calculates the new one, and tries to swap. If somebody was faster, it fails, and simply begins again:

```text
thread 0 reads 5
thread 1 reads 5
thread 1 swaps 5 for 6      done
thread 0 swaps 5 for 6      fails: it is 6 already. Read again!
```

### Your task

Write `run_swaps`. `turns` says which thread runs next. A thread reads in one turn, and tries to swap in its next one, again and again. Return the counter, which begins at 0, and the
number of failures.

### Why it is good

Whenever one thread fails, another one has made progress. So nobody can block all the others.
