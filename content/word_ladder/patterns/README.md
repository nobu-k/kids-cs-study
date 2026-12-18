With `is_one_step`, you can find all edges of the graph: compare every word with every other word.
For 100,000 words, these are about 5 billion pairs. That is too slow, so think about the rule again.

### Model

`cold` and `cord` are connected because both look like `co_d`, with any letter in place of the `_`.
Let us call `co_d` a **pattern**. Two words are one step apart if they share a pattern:

```text
cold:   _old   c_ld   co_d   col_
cord:   _ord   c_rd   co_d   cor_
                      ----
```

This is the important idea of this chapter. The question "which words are *similar* to this one?" is
difficult for a hash map, because it finds only keys that are exactly the same. But the question
"which words have *the same pattern*?" is easy.

### Your task

Write `patterns`. It returns a list with the patterns of a word. For each letter, there is one
pattern in which a `_` takes the place of this letter. The gap moves from the left to the right.

### Cost

O(k²) for a word with k letters: k patterns with k characters each. Words are short, so that is
fast.
