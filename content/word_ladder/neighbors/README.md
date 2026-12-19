Now the index pays off. To find all words that are one step away from `cold`, look only into its
four drawers:

```text
_old   cold, bold, gold
c_ld   cold
co_d   cold, cord            neighbors:  bold, gold, cord
col_   cold
```

The word itself is in every one of its drawers, and it is not its own neighbor. Every other word can
be in one of them only. (Why? A word that shares two patterns with `cold` has the same letters at
all positions.)

### Your task

Write `neighbors`. It gets the index and a word, and returns the list of the words that are one step
away, in any order.

The word does not have to be in the list from which the index was built, so a drawer may be missing.

### Cost

It depends only on the number of letters and of neighbors, and not on the number of all words.

Press **Measure** to compare it with `is_one_step` for every word of the list.
