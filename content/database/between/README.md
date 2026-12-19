```text
SELECT * FROM orders WHERE price BETWEEN 10 AND 50
```

A dictionary does not help here: you would have to look up 10, 11, 12, and so on. But if the prices are **sorted**, all
matching ones stand side by side:

```text
5   7   12   30   99
        [12   30]
```

Two binary searches find the beginning and the end. That takes about 40 steps, even for a million prices.

### Your task

Write `between`. The prices are sorted. Return all that are at least `low` and at most `high`, without looking at every price.
