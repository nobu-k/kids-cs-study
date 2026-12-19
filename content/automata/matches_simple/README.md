Programmers search for texts with patterns, the **regular expressions**. Behind them are automata. You write a small
version with two rules:

```text
a        matches an a, and the same for every other letter
.        matches any single character

c.t      matches cat and cut, but not cart
```

The whole text has to match, not only a part of it.

### Your task

Write `matches_simple`, recursively. (A loop would do as well. But in the next section, the recursion will pay off.)
