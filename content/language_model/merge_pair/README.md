There are too many words for a table, and new ones appear every day. Single letters would work, but then the texts become very long. Models use something in between, the **tokens**:
frequent pieces of text.

They are found with a simple trick. Begin with single letters. Find the most frequent pair of neighbors, and make it **one** part. Repeat this thousands of times:

```text
l o w _ l o w e r _ l o w          the pair (l, o) is the most frequent one
lo w _ lo w e r _ lo w             now it is (lo, w)
low _ low e r _ low
```

### Your task

Write `merge_pair`. Wherever `first` and `second` stand side by side, they become a single part. Go from the left to the right.

The last test does it 25 times with the story about the fox, and prints the tokens that it has found.
