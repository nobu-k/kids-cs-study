A larger flat costs more. How much exactly? Often, a straight **line** describes such data well enough:

```text
price = a · size + b
```

But which `a` and `b` are the best ones? First you need a measure for how bad a line is. For each point, compare what the line says with the real value,
and **square** the difference:

```text
line: a = 2, b = 1
point (1, 4)     the line says 3      error 1      squared 1
point (2, 2)     the line says 5      error 3      squared 9
                                      average      5
```

### Your task

Write `mean_error`. It returns the average of the squared errors.
