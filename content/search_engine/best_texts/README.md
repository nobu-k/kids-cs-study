Now each text has a score. People want to see the best ones, the best first, and only a few of them. Texts with the score 0 do not contain anything
useful, so they are left out.

```text
text     0     1     2     3     4
score    7     0     9     2     9

best three:   2   4   0
```

Equal scores need a rule, too. Otherwise, the order could change each time, and somebody who turns a page would see the same text again.

### Your task

Write `best_texts`. It returns the numbers of the `count` texts with the greatest scores. If two are equal, the smaller number comes first.

### What is missing to a real search engine?

It also asks how many other pages link to a page, and what others clicked on. And it never sorts everything: with a **heap** of the size `count`, it is
enough to look at each score once.
