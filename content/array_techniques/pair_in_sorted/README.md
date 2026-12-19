You look for two numbers with a given sum, and the numbers are **sorted**. Two loops would try all
pairs: O(n²). But the order tells you much more:

```text
target 22

 [ 2 | 3 | 7 | 11 | 15 | 19 ]
   ↑                     ↑        2 + 19 = 21, too small. 2 already has the largest partner,
  low                   high      so 2 can never be enough. Forget it.

 [ 2 | 3 | 7 | 11 | 15 | 19 ]
       ↑                 ↑        3 + 19 = 22, found
```

Each comparison rules out one number **with all its partners**, not only one pair. This technique is
called **two pointers**: two positions move through the array, and neither ever goes back.

### Your task

Write `pair_in_sorted`. It returns the positions of two numbers with this sum, the smaller position
first, or `None`. Each number may be used only once. If there are several pairs, any of them is fine.

### Cost

O(n): with every step, the two positions come closer by one. It needs no additional memory, unlike
a solution with a hash set. But it only works if the numbers are sorted.
