### Data structure

Imagine a cupboard with one drawer for each pattern. Put a card with the word `cold` into the
drawers `_old`, `c_ld`, `co_d` and `col_`, and do the same with all other words. Afterwards, the
words in one drawer are exactly those that share this pattern:

```text
_old   cold, bold, gold
c_ld   cold
co_d   cold, cord
col_   cold
_ord   cord, word
...
```

The cupboard is a hash map. Its keys are the patterns, and its values are lists of words. Such a map
is called an **index**, like the index at the end of a book: it takes some work to create it, but
then it answers every question quickly. A search engine does the same with the words of web pages.

### Your task

Write `build_index`. It returns the hash map (a `dict` in Python) for a list of words. Within a
drawer, the words have the same order as in the list.

When a pattern appears for the first time, its list does not exist yet. `patterns` from the last
section is provided.

### Cost

For n words with k letters, there are n * k entries. With 100,000 words of 4 letters, these are
400,000 instead of 5 billion comparisons.
