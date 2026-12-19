To **sort** numbers means to put them in ascending order. Computers do it all the time, because many
things are easier with sorted data: finding a number, spotting duplicates, showing a list to a
person. This topic presents several methods. In the end, you will compare them.

**Insertion sort** is how many people sort playing cards. The cards on the left are sorted already.
Take the next one out, move the larger cards one place to the right, and put it into the gap.

```text
[ 2 | 7 | 9 | 5 ]     2, 7 and 9 are sorted. Take out the 5.
[ 2 | 7 | 9 |   ]
[ 2 | 7 |   | 9 ]     9 is larger: move it to the right
[ 2 |   | 7 | 9 ]     7 is larger: move it to the right
[ 2 | 5 | 7 | 9 ]     2 is not larger: put the 5 here
```

### Your task

Write `insertion_sort`. It changes the list itself and returns nothing.

In the topic Vector, there is a version that swaps neighbors. This one is faster: moving a number
into a gap is half the work of a swap.

### Cost

If the numbers are in the wrong order at first, each number has to pass all the others: about n²/2
steps. For 1,000 numbers that is half a million. But if the list is sorted already, n steps are
enough. Press **Measure** to see the difference.
