`reachable` returns all nodes of a graph that you can get to from `start`, with a breadth-first
search. Each node should be in the result exactly once. But some of them appear several times.

You could remove the duplicates from the result at the end. Do not do that! It would hide the
mistake, but the program would still do the work again and again.

### The method: count

Count how often something happens. If a graph has 5 nodes, each of them should be put into the queue
once, so there should be 5 steps. Print each node when it is **added** to the queue. Who adds the
same node a second time, and why was it allowed to?

```text
       1
     /   \
   0       3 --- 4
     \   /
       2
```

In larger graphs, the number of unnecessary steps doubles with each such diamond. After 30 of them,
the program would have to do a billion steps.

### Your task

Find the mistake and correct it.
