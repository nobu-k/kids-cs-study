What is 1 + 2 + 3 + ... + 100? There is a story about Carl Friedrich Gauss, who became a famous
mathematician later. When he was a boy, his teacher gave this exercise to the class to have some
peace. Gauss had the result after a few seconds.

```text
1 + 2 + 3 + 4 + 5 + 6

1 + 6  =  7
2 + 5  =  7
3 + 4  =  7
```

### Your task

Write `sum_up_to`. It returns the sum of all numbers from 1 to n. You could write a loop, which takes
O(n). But find a way **without** a loop: the last test asks for the sum up to a number with 18 digits.

### Cost

A formula takes the same few steps for every n. This is written as **O(1)** and called *constant*. It
does not mean that there is only one step, but that their number does not depend on n.

In the next topics, you will see other things that take O(1), such as reading an element of an array
at any position. Often, the trick is to calculate something instead of searching for it.

Press **Measure** to compare your function with a loop.
