All parts are ready. Begin at the start, and let `next_word` lead you from word to word, until you arrive at
the goal:

```text
cold (4)  ->  cord (3)  ->  card (2)  ->  ward (1)  ->  warm (0)
```

Because the search went backwards, this way has the right direction already. There is nothing to
turn around.

### Your task

Write `find_ladder`. It returns a shortest ladder as a list of words, including the start and the
goal. If there is none, it returns `None`. Both words are in the list of words.

Use `build_index`, `steps_to` and `next_word` from the earlier sections. Words that cannot reach the goal are
missing in the result of `steps_to`.

### Try more

The output of the tests shows three ladders. The longest of them has 14 words. Could you have found
it by hand?

You can also use the program to *create* puzzles. `steps_to` knows the steps for all words, so a
word with a high number is a difficult start.
