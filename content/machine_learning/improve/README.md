You stand on a mountain in the fog and want to go down into the valley. You see nothing, but you feel where it goes down. So you take a small step in
this direction, and again, and again.

The height is the error, and your position is given by `a` and `b`. Where it goes up is easy to calculate:

```text
slope for a  =  2 · average of  error · x
slope for b  =  2 · average of  error              with  error = a · x + b - y
```

Go a small step **against** the slope. How small is decided by the `rate`. The method is called *gradient descent*. Large networks learn in the same way,
only with billions of numbers instead of two.

### Your task

Write `improve`. It returns the new `a` and the new `b` after a single step.

The first test shows how the line finds its place.
