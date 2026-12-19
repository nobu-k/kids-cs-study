Which method is the fastest one? **Measure** it. But be fair: each method must get the same, unsorted numbers. Some methods change the list itself, so give them a **copy**.

### Your task

Write `milliseconds`: copy the numbers, look at the clock, call the method with the copy, and look at the clock again.

The first test lets four methods compete. Then think about these questions:

1. Insertion sort is last for mixed numbers, but first for sorted ones. Why?
2. Change `COUNT` to twice the value. Which times double, and which become four times as long?
3. Change `COUNT` to 20. What happens to the order?

### There is no best method

| Method | Mixed | Sorted already | Good to know |
|---|---|---|---|
| Insertion sort | O(n²) | O(n) | Hard to beat for short lists |
| Merge sort | O(n log n) | O(n log n) | Never slow, but needs a second list |
| Quicksort | O(n log n) | O(n log n) | Needs no second list, O(n²) in rare cases |
| Counting sort | O(n + k) | O(n + k) | Only for small whole numbers |

So the functions in standard libraries **combine** them, for example merge sort with insertion sort for short parts.
