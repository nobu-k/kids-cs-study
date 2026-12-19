In 1997, the spacecraft Pathfinder landed on Mars, and then its computer restarted again and again. The reason: an **unimportant** task had a lock that the
most important one needed. And a third one, in the middle, did not let the unimportant one finish:

```text
task        priority   
0 bus       9          waits for a lock that task 2 has
1 radio     5          needs no lock, and runs all the time
2 weather   1          has the lock, but does not get any time
```

So the radio was in fact more important than the bus. The cure, sent over 190 million kilometers: whoever holds a lock **inherits** the priority of those who wait for
it. Then the weather task has the priority 9, finishes quickly, and releases the lock.

### Your task

Write `inherit`. `waits_for[i]` is the task that has the lock which `i` needs, or `None`. Return the priorities that really count.
