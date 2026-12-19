Each access needs a look into two tables or more, and these tables are in the memory, too. So everything would be three times slower. The processor therefore remembers the last
translations in a tiny cache, the **TLB**.

It must be incredibly fast. So there is no searching: each page has **one** slot where it can be.

```text
4 slots:   page 5 can only be in the slot 5 % 4 = 1

pages   5      5      9              5
slot 1  5      5      9              5
        miss   hit    miss: 9 takes  miss again
                      the slot of 5
```

### Your task

Write `count_misses` for a TLB with `slots` slots, which are empty at first.

### What you can do

Programs that work through their data in order stay on the same page for a long time, and hardly ever miss. A linked list whose nodes are all over the memory misses all the
time. You have seen the difference in the topic Cost.
