### The problem

Somebody has sent you a message, but the space key was broken:

```text
message:   carpetsit
words:     car  carpet  carpets  sit

result:    carpet sit
```

You have a list of all words that can occur. It is not enough to take the first word that fits: after
`car`, there is no word for the rest `petsit`. The longest word is wrong, too: after `carpets`, only
`it` is left.

### Your task

Write `add_spaces`. It returns the text with a space between the words, or `None` if the text cannot
be split into words of the list. If there are several results, any of them is fine. Each word may be
used several times.

The last test has a text with many possibilities. If your function tries all of them, it will take too
long.

<details>
<summary>Why this tool? (Read this after you have solved it.)</summary>

**Dynamic programming**. Trying a word and going on with the rest is a good start, like
**backtracking** in the topic Sudoku. But many different ways lead to the same rest of the text, and
it would be split again each time. If you remember the result for each position, each rest is looked
at only once. (A recursive function with a memory is just as good as a table.)

The words are looked up at each position. With many words, a **hash set** or a **trie** makes this
faster.

This is a real problem: Chinese, Japanese and Thai are written without spaces.

</details>
