A compressed text is only useful if you can get the original back. There are no separators between
the codes. But the tree tells you where each of them ends.

### Algorithm

Start at the root. For each bit, go to the left (0) or to the right (1). When you arrive at a leaf,
you have found a letter. Write it down and start at the root again.

```text
bits 0 110 ...

0    left: a leaf. Write a, and go back to the root.
1    right
1    right
0    left: a leaf. Write b, and go back to the root.
```

### Your task

Write `decode`. It gets the bits and the tree, and returns the text.

### Why it always works

The decoder never has to guess, because no code is the beginning of another one. Telephone numbers
work in the same way: if 911 is the number for emergencies, no other number may begin with 911.
