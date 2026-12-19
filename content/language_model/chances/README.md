Large models do not count. They calculate a **score** for each possible word, and then they turn the scores into chances that add up to 1. How bold the model is
depends on one number, the **temperature**:

```text
scores         fox 2.0    bear 1.0    river 0.0

temperature 1      67 %       24 %         9 %
temperature 0.5    87 %       12 %         2 %          careful
temperature 5      40 %       33 %        27 %          wild
```

The formula is called *softmax*: take `e^(score / temperature)` for each word, and divide it by the sum of all of them.

### Your task

Write `chances`. It returns the chance for each score, in the same order.

The first test draws the chances for five words at different temperatures.
