All parts are ready. Connect them: which words are wrong, and what could be meant?

```text
Dear frend, I recieve a leter …

frend     ->  friend, from, read
recieve   ->  receive
leter     ->  letter, left, after
```

### Your task

Write `check_text`. It returns a dictionary with the suggestions for each unknown word.

To check your own text, open **Standard input** below the code and write it there. The dictionary of the test is small, so many right words are unknown. A real one has
100,000 words or more, but thanks to the trie, your program could handle it.

### Ideas for going on

- **Swapped letters** like in `recieve` are very frequent. Can you change `next_row` so that they are a single change?
- **Keys that are next to each other**, like n and m, are easily confused. Replacing them could cost less.
