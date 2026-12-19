All methods so far compare two numbers at a time. It can be proved that such a method needs at least
about n log n comparisons for n mixed numbers. To be faster, you have to know more about the
numbers.

Suppose all of them are small, for example ages or grades. Then there is no need to compare
anything. Count how many times each number occurs, and write it down that many times:

```text
numbers   2, 0, 3, 2, 0, 2

number    0   1   2   3
count     2   0   3   1

result    0, 0, 2, 2, 2, 3
```

### Your task

Write `counting_sort`. All numbers are smaller than `limit`, and none is negative. Return a new
list.

### Cost

Counting takes one step for each number. Writing the result takes one step for each number and one
for each counter. With k as the limit, that is O(n + k), which is less than O(n log n) if k is not
much larger than n.

The price is the space for the counters. To sort the two numbers 5 and 3,000,000,000 in this way,
you would need three billion of them. The next section solves this problem.
