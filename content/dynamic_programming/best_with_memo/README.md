`best_with_item` decides about one item, if it knows the best values **without** it. Ask for them, with
recursion:

- **Leave it:** the best value of the items before it, with the same capacity.
- **Take it:** its value, and the best value of the items before it, with the capacity that is left.

For the coins, a question was a single number. Now it consists of **two**: how many items may you still
choose from, and how much can you carry? So the key of the memo is a pair:

```text
key                  value
(3, 4)               9         the best value of the first 3 items, if you can carry 4
```

### Your task

Write `best_with_memo`. It returns the best value of the first `count` items for `capacity`. The last of
them is `items[count - 1]`. The memo is empty at first.

Each item is a tuple `(weight, value)`.

### Cost

Without the memo, each item doubles the number of calls: O(2ⁿ). With it, there are at most n · c different
questions for n items and the capacity c. Usually, there are fewer, because many of them are never asked.
