If a node gets too many keys, it is divided. The **middle key** does not stay in any of the two nodes. It will move up into the
parent, and separate them there:

```text
[10  20  30  40  50]      ->      30
                                /    \
                          [10  20]  [40  50]
```

### Your task

Write `split`. The given node keeps the left half. Return the middle key and a **new** node with the right half. If there are children,
they have to be divided as well.
