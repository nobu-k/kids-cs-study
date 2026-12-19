You could calculate the distance to each word of the dictionary. But most of this work is wasted:
for `plan`, `plane`, `planet` and `plant`, you would calculate the rows for `p`, `l`, `a` and `n`
four times.

In a trie, these words share their first nodes. So walk through the trie and take the current row
with you. Each step to a child adds one letter, and therefore one row. Each node of the trie needs
its row only once.

### When to give up

There is an even bigger advantage. Look at the smallest number in each row of a table: it never gets
smaller from one row to the next. So if all numbers in a row are larger than the limit, no word
below this node can be similar enough, and you can **skip the whole branch**.

```text
typed: tan, limit 1                    t   a   n

                  row for "te"      2   1   1   2     there is a 1: go on
                  row for "up"      2   2   2   3     everything is above 1: give up
```

### Your task

`similar_words` is provided. It starts with the root and the first row. Write `visit`, which does
the work for one node:

1. If a word ends at this node, the last entry of the row is its distance. If it is not larger than
   the limit, add the pair of the distance and the word to `found`.
2. If the smallest number of the row is not larger than the limit, visit all children, in
   alphabetical order.

`letters` are the letters on the way to the node.

Then press **Measure**. It compares your function with one that looks at every word.
