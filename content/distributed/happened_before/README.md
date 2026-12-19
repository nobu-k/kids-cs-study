A single counter cannot tell you whether an event is the **cause** of another. For this, each computer keeps a whole list: how many events does it
know from **each** computer?

```text
        A  B  C
x      [2, 1, 0]        x knows 2 events of A and 1 of B
y      [2, 3, 1]        y knows everything that x knows, and more:  x happened before y
z      [3, 0, 0]        z knows more from A than y, but less from B:  nobody was first
```

### Your task

Write `happened_before`. It returns whether the first event happened before the second one: no number is larger, and at least one is
smaller.
