Look at this cycle. Going around once has the length 1 - 3 + 1 = -1:

```text
      5             1
0 ---------> 1 ---------> 2
             ^          /
              \       /
             1 \     / -3
                \   v
                  3
```

Every time you go around, the way gets shorter: 5, 4, 3, 2, ... There is always a better one, so
there is **no shortest way** to these nodes.

How can a program notice that? After n - 1 rounds, `bellman_ford` has found all shortest ways, if
there are any. One more round must not improve anything. If it does, there is a **negative cycle**.

### Your task

Write `has_negative_cycle`. It returns whether a cycle with a negative length can be reached from
the start. Call `bellman_ford` first, and then try to relax every edge once more.

### Cost

O(n * e) for n nodes and e edges.

### Where it is used

In currency trading: if you exchange euros for dollars, dollars for yen, and yen for euros, and have
more than before, that is a negative cycle. The weights are calculated from the exchange rates.
