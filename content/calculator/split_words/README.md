`word_end` finds the end of one word. The next word begins right there:

```text
 2     *     (  3  0  -  x  )
 |     |     |  |     |  |  |
 2     *     (  30    -  x  )
```

Spaces separate words, but they are not words themselves.

### Your task

Write `split_words`. It returns all words of the text as a list of texts, without the spaces. Walk from word to
word with `word_end`. For a space, it returns the next position, as for any other sign.

In Rust, the text is turned into the list `letters` already, and `letters[start..end].iter().collect()` turns a
part of it into a `String`.
