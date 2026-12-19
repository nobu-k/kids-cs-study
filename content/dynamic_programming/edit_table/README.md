`fewest_changes` needs the distances between shorter words. So compare the **beginnings** of the two words, and
write all distances into a table. It has a row for each beginning of the first word, and a column for each
beginning of the second one:

```text
            l   a   n   e
        0   1   2   3   4
    p   1   1   2   3   4
    l   2   1   2   3   4
    a   3   2   1   2   3
    n   4   3   2   1   2        the distance is the last entry
```

The entry in row i and column j is the distance between the first i letters of `a` and the first j letters of
`b`.

The first row and the first column are easy. To turn nothing into j letters, insert j letters. To turn i
letters into nothing, delete all of them. All other entries come from `fewest_changes`, and the three distances
that it needs are right beside them: diagonally above, above, and to the left.

### Your task

Write `edit_table`. It returns the table as a list of rows.

### Cost

For words with m and n letters, the table has (m + 1) · (n + 1) entries, so the cost is O(m · n).

### With a memo

This works with recursion and a memo, too. What would be the key? A question is "how far are the first i
letters of `a` from the first j letters of `b`", so it is the pair `(i, j)`. The loop is the better choice
here: nearly all entries are needed, and for long texts, too many calls would wait for each other.
