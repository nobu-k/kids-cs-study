Sometimes you know only a part of a text. `LIKE` compares it with a **pattern**, in which two characters are special:

```text
%    any number of characters, also none
_    exactly one character

'J%'       begins with J             Jane Austen, Jules Verne
'%y'       ends with y               Leo Tolstoy, Mary Shelley
'%o_k%'    contains an o, any character, and a k
```

### Your task

Return the titles that begin with the word "The". A title like "Themes" does not count.

### Cost

A pattern that begins with `%` makes the database read the whole table. To search in many long texts, there is something better: see
the topic Full-text search.
