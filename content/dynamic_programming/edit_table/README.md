How similar are two words? One answer is the **edit distance**: the smallest number of changes that
turn one word into the other one. A change is to insert a letter, to delete a letter, or to replace
a letter by another one.

```text
plan  --->  lan  --->  lane          distance 2: delete p, insert e
```

Spell checkers use it to find the word that you probably meant, and biologists compare genes in this
way.

### Algorithm

Compare the beginnings of the two words. The table has a row for each beginning of the first word
and a column for each beginning of the second one. The entry in row i and column j is the distance
between the first i letters of `a` and the first j letters of `b`.

The first row and the first column are easy: to turn nothing into j letters, insert j letters. To
turn i letters into nothing, delete all of them. For the other entries, look at the last letters:

- If they are **equal**, they need no change. Take the entry diagonally above, at [i - 1][j - 1].
- If they are **different**, there are three possibilities. Take the best one, plus 1 for the
  change: replace the letter (entry [i - 1][j - 1]), delete the letter of `a` (entry [i - 1][j]), or
  insert the letter of `b` (entry [i][j - 1]).

```text
            l   a   n   e
        0   1   2   3   4
    p   1   1   2   3   4
    l   2   1   2   3   4
    a   3   2   1   2   3
    n   4   3   2   1   2        the distance is the last entry
```

### Your task

Write `edit_table`. It returns the table as a list of rows.

### Cost

For words with m and n letters, the table has (m + 1) · (n + 1) entries, so the cost is O(m · n).
