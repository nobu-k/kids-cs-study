Nobody has to choose the weights. The neuron gets an example, answers, and hears the right answer. If it was wrong, it changes its weights a little:

```text
error = right answer - own answer            1, 0 or -1

new weight = weight + error · input          for each input
new bias   = bias + error
```

If it should have fired but did not, the weights of the active inputs become larger. If it was too eager, they become smaller.

### Your task

Write `learn`. It returns the new weights and the new bias.

The first test shows the examples and what the neuron thinks, after every few examples. The border is always a straight line.
