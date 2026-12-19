### The problem

The **median** is the number in the middle when the numbers are sorted. It tells more about a typical
value than the average, which a single extreme number can spoil. Internet providers watch the
response times of their servers in this way.

The numbers arrive one after the other, and after each of them you want to know the median so far:

```text
new number      numbers so far, sorted        median
5               5                             5
1               1 5                           1
9               1 5 9                         5
2               1 2 5 9                       2
7               1 2 5 7 9                     5
```

If there is an even number of them, take the smaller one of the two in the middle.

### Your task

Write `medians`. It gets the numbers in the order in which they arrive and returns the list of the
medians.

Numbers arrive quickly: the last test has thousands of them, and wants the answer within a second.

<details>
<summary>Why this tool? (Read this after you have solved it.)</summary>

Two **heaps**. You never need all the numbers in their order. Only the place between the two halves
matters, and there a heap with the largest number on top meets one with the smallest number on top.
Each new number takes O(log n).

In Python, there is an easy alternative: keep a sorted list and put each number in its place with
`bisect.insort`. Finding the place takes O(log n), but making room there takes O(n), as you know from
the topic Vector. Moving memory is so fast that this is a good solution up to some ten thousands of
numbers. What you can measure counts more than what the theory says.

A **balanced tree** whose nodes know the size of their sides would work, too. It could also remove
numbers that are no longer needed.

</details>
