The codes come from a tree. Its leaves are the letters. The way from the root to a letter is its
code: 0 for left, 1 for right. So letters close to the root have short codes.

```text
              11
            /    \
        a: 5      6
                /   \
              2       4
             / \     / \
          c: 1 d: 1 b: 2 r: 2
```

There is a second advantage. Codes have different lengths, so how do you know where one ends and the
next one begins? Since letters are only at the ends of the ways, no code is the beginning of another
one, and there is no need for a separator.

### Algorithm

Which tree is the best? Build it from the bottom. The two rarest letters should have the longest
codes, so put them together first:

1. Make a tree with a single leaf for each letter. Its number is how often the letter occurs.
2. Take the two trees with the **smallest numbers**, and unite them to one tree with a new root. Its
   number is the sum of the two numbers.
3. Repeat step 2 until there is only one tree left.

To take the smallest one again and again is the job of a heap, and `MinHeap` is provided.

### Your task

Write `build_tree`. To always get the same tree, follow these rules. Add the letters to the heap in
alphabetical order, and number all trees in the order in which you create them. An item in the heap
is a tuple `(count, number, tree)`. If two counts are equal, the older tree is taken first. The
first tree that you take becomes the left side, the second one the right side.

The text has at least two different letters.
