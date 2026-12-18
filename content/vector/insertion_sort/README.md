To sort means to put the elements in ascending order. **Insertion sort** works the way many
people sort playing cards in their hand: the cards on the left are already sorted, and you
put the next one where it belongs among them.

```text
[ 7 | 2 | 9 | 5 ]     7 alone is sorted
[ 2 | 7 | 9 | 5 ]     2 moved to the left of 7
[ 2 | 7 | 9 | 5 ]     9 is already in the right place
[ 2 | 5 | 7 | 9 ]     5 moved to the left of 9 and 7
```

### Your task

Write `insertion_sort`. Go through the positions from left to right. Let the element there
trade places with its left neighbour for as long as the neighbour is greater. Use
`self[i] < self[j]` to compare two elements and `self.swap(i, j)` to exchange them.

An element that reaches position 0 has no left neighbour anymore. Make sure that your code
stops there.

### Cost

If the elements are in reverse order, every one of them has to travel all the way to the
front: O(n²). But if they are almost sorted, hardly any of them moves, and it is close to O(n).
For short vectors, insertion sort is faster than methods that are better in theory.

### In standard libraries

The sort functions of Rust, C++ and Python use insertion sort for short pieces, combined with
a faster method for long ones. A later section shows such a method.
