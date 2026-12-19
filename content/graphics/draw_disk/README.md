A circle contains all points that are not farther away from its center than the **radius**. You know how to calculate the distance from
Pythagoras:

```text
distance² = (x - cx)² + (y - cy)²
```

So you can simply ask every cell of the canvas whether it belongs to the disk. Compare the **squares**. This saves the square root, and all
numbers stay whole.

### Your task

Write `draw_disk`. It colors all cells whose distance to `(cx, cy)` is at most `radius`. The disk may reach beyond the edge of the
canvas.
