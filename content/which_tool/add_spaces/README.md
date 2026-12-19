### The problem

This continues the last problem, so solve that one first. Now the message should get its spaces back:

```text
message:   carpetsit
words:     car  carpet  carpets  sit

result:    carpet sit
```

### Your task

Write `add_spaces`. It returns the text with a space between the words, or `None` if the text cannot
be split into words of the list. If there are several results, any of them is fine.

The first half is provided. `last_words` is nearly the answer to the last problem. But instead of "yes", it
writes down **the word that ends** at each position:

```text
position     0   1   2   3    4   5   6       7        8   9
letter           c   a   r    p   e   t       s        i   t
last word    ""  -   -   car  -   -   carpet  carpets  -   sit
```

The word at position 6 ends with the sixth letter. How do you find all words of the message in this table?

<details>
<summary>Why this tool? (Read this after you have solved it.)</summary>

The answer to "is it possible?" is often not enough. With **dynamic programming**, you get the way to the
solution as well, if you write down the last step for each entry, and walk back from the end. This is how you
found the packed items of the knapsack, and the changes between two words.

</details>
