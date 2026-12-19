A single neuron can only draw a **straight** border. So it can never learn "exactly one of both", the XOR that you know from the logic gates:

```text
y
1    1   0         No straight line separates the ones from the zeros.
0    0   1
     0   1   x
```

This insight nearly ended the research in 1969. The solution is a second **layer**: neurons whose inputs are the answers of other neurons.

```text
x ---> "at least one" --\
   X                      ---> "the first, but not the second"
y ---> "both" ----------/
```

### Your task

Write `exactly_one`. Use `fires` three times, and find the weights and the biases yourself. (Networks find them on their own, with the method from the section
`improve`.)
