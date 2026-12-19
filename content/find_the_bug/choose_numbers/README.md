`choose_numbers` finds all ways to choose some of the numbers so that their sum is `total`. It tries
each number, and lets the recursion choose the others.

```text
choose_numbers([1, 2, 3, 4], 5)    should be [1, 4] and [2, 3]
```

The program finds something, but the lists contain far too many numbers.

### The method: compare the state before and after

Recursive functions are hard to follow if you want to follow everything. You need not. Take **one**
call and treat it as a black box. Print the shared data just **before** the call and just **after**
it. The call tries something out. When it returns, should the data be different from before?

### Your task

Find the mistake and correct it. All calls share one list, `chosen`.
