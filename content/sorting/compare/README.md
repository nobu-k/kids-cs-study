There is nothing to write in this section. Run the program. It sorts three different lists with four
methods and prints the times in milliseconds.

### Questions

Try to answer them before you read on.

1. Which method is the fastest for mixed numbers? For sorted ones?
2. Insertion sort is last in the first column, but first in the second one. Why?
3. Change `COUNT` to twice the value. Which times double, and which become four times as long?
4. Change `COUNT` to 20. What happens to the order of the methods?

### Answers

There is no best method. It depends on the data:

| Method | Mixed numbers | Sorted already | Good to know |
|---|---|---|---|
| Insertion sort | O(n²) | O(n) | Hard to beat for short lists |
| Merge sort | O(n log n) | O(n log n) | Never slow, and stable, but needs a second list |
| Quicksort | O(n log n) | O(n log n) | Needs no second list, O(n²) in rare cases |
| Counting sort | O(n + k) | O(n + k) | Only for small whole numbers |

### In standard libraries

They combine methods. Python's `sorted` and Rust's `sort` look for parts of the list that are sorted
already and merge them. For short parts, they use insertion sort. Rust's `sort_unstable` and C++'s
`std::sort` begin with quicksort, use a simpler method for short parts, and switch to heapsort if
the pivots are bad.

Now you know why the sort functions of these languages are hundreds of lines long.
