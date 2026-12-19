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

The tree is built from the bottom. At the beginning, each letter is a tree of its own, with a single leaf. The
next section unites them, the rarest ones first. "The rarest one" is a job for a **heap**, and `MinHeap` is
provided.

### Your task

Write `make_leaves`. It returns a heap with one item for each letter: `(count, number, tree)`. The tree is
a `Leaf`, and the count is how often the letter occurs.

The **number** decides which tree is taken first if two counts are equal. Go through the letters in alphabetical
order, and number them 0, 1, 2 and so on. Then you always get the same tree.
