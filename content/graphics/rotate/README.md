To turn a figure around the point `(0, 0)`, turn each of its corners. For this, there are two formulas:

```text
new x = x · cos(angle) - y · sin(angle)
new y = x · sin(angle) + y · cos(angle)
```

The angle is not given in degrees but in *radians*: a full turn is `2 · π`, about 6.28.

### Your task

Write `rotate`. It returns the new position as a pair.

The first test turns a star, with the function `draw_line` that you already know. A film is nothing but many pictures, each of them a little
different from the last one.
