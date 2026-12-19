Each of the three functions leaves the words that it does not understand for somebody else. But after the whole
expression, there is nobody else:

```text
2 + 3 4          parse_sum returns the tree of 2 + 3,  and the list still contains  4
(1 + 2) )        parse_sum returns the tree of 1 + 2,  and the list still contains  )
```

If nobody looks at the rest, the calculator says 5 to the first line, although the line has a mistake. Wrong
input that seems to work is worse than an error, because nobody notices it.

### Your task

Write `parse_all`. It returns the tree of all words. If words are left over, it reports the first one of them
as an error: in Python with a `ValueError`, in Rust with an `Err`.
