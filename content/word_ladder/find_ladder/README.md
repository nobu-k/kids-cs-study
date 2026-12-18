Every word has a sign with its number of steps to the goal. So the rest is easy. Begin at the start,
and always go to a neighbor with a **smaller** number:

```text
cold (4)  ->  cord (3)  ->  card (2)  ->  ward (1)  ->  warm (0)
```

Can you get stuck? No. If a word is 4 steps away from the goal, then the next word on its shortest
way is 3 steps away. So there is always a neighbor with a smaller number, until you arrive.

Because the search went backwards, this way has the right direction already. There is nothing to
turn around.

### Your task

Write `find_ladder`. It returns a shortest ladder as a list of words, including the start and the
goal. If there is none, it returns `None`. Both words are in the list of words.

Use `build_index`, `steps_to` and `neighbors` from the earlier sections. If there are several
ladders of the same length, any of them is right.

### Try more

The output of the tests shows three ladders. The longest of them has 14 words. Could you have found
it by hand?

You can also use the program to *create* puzzles. `steps_to` knows the steps for all words, so a
word with a high number is a difficult start.
