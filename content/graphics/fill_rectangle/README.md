A picture on the screen is a table of dots, and each dot has a color. Everything that you see, every letter and every window, is
drawn by a program that sets such dots.

Our dots are a bit larger. The position is given by a column `x` and a row `y`, and the row 0 is at the **top**:

```text
        x = 0 1 2 3 4
y = 0       . . . . .
y = 1       . r r r .         fill_rectangle(canvas, 1, 1, 3, 2, "r")
y = 2       . r r r .
```

### Your task

Write `fill_rectangle`. It colors all cells of a rectangle. `left` and `top` are the position of its first corner. The rectangle always
fits on the canvas.

The first test draws a picture with your function.
