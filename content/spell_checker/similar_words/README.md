The words `plan`, `plane`, `planet` and `plant` begin in the same way. So do not calculate their
first rows four times.

In a trie, these words share their first nodes. So walk through the trie and take the current row
with you: each step to a child adds one row.

### When to give up

The smallest number of a row never gets smaller in the next row. So if all numbers are larger than
the limit, no word below this node is similar enough: **skip the whole branch**.

```text
typed: tan, limit 1                    t   a   n

                  row for "te"      2   1   1   2     there is a 1: go on
                  row for "up"      2   2   2   3     everything is above 1: give up
```

### Your task

Write `visit`, which does the work for one node. `similar_words` calls it for the root:

1. If a word ends here and its distance, the last entry of the row, is not larger than the limit,
   add the pair of distance and word to `found`.
2. If the smallest number of the row is not larger than the limit, visit all children, in
   alphabetical order.

`letters` are the letters on the way to the node.

Then press **Measure** to compare it with a search through all words.
