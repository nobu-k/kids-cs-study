Now you can write what a phone does after each letter: find all words that begin with the letters
typed so far.

```text
words: in, tea, ten, to

complete("te")    tea, ten
complete("t")     tea, ten, to
complete("x")     nothing
```

### Algorithm

All words with the same beginning are in the same part of the tree. So go to the node for the
beginning, and collect everything below it. The rest of the tree does not matter, however large it
is.

### Your task

Write `complete`. Both steps are methods that you know already.

Then press **Measure**. It compares your method with a search through the list of all words.
