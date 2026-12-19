A truck delivers packages, one trip per day. The packages are already in line, and their order must not
change. Each day, the truck takes the next packages, as many as it can carry.

```text
weights:   3   2   2   4   1   4         the truck can carry 6

day 1:   [ 3   2 ]                       the next 2 would be too much
day 2:           [ 2   4 ]
day 3:                   [ 1   4 ]       3 days
```

In the next section, you will look for the **smallest truck** that is fast enough. But first, answer an
easier question: if the truck is known, how many days does it need?

### Your task

Write `days_needed`. It gets the weights of the packages and the weight that the truck can carry. No
package is heavier than that. Without packages, it takes 0 days.

### Cost

O(n): each package is loaded once.
