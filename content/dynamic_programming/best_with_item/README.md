You may take home as much as you can carry. Each item has a weight and a value, and there is only
one of each. Which items give you the greatest value without being too heavy?

```text
               weight   value
item 0  lamp      1        2
item 1  radio     3        5          you can carry 5
item 2  clock     4        6
```

Trying all combinations is possible for three items. But each item doubles their number, and for 50
items there are more than a quadrillion. This is the **knapsack problem**.

### The idea

Look at a single item, e.g. the clock. Suppose you knew the best values **without** it, for every
capacity:

```text
capacity             0   1   2   3   4   5
lamp and radio       0   2   2   5   7   7
```

There are two possibilities. The better one wins:

- **Leave it.** With capacity 5, the others give you 7.
- **Take it.** You get its value of 6. It weighs 4, so there is a capacity of 1 left for the others, which
  gives you 2 more. Together that is 8.

### Your task

Write `best_with_item`. `previous` is the list of the best values without the item. Return the best value
for `capacity` if you may also take the item. If it is too heavy, you can only leave it.
