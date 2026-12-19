The red ball in the last section looks like a flat disk. What is missing is **light**. A surface is bright if it faces the light, and dark if it
turns away. You need two directions with the length 1:

- `normal`: the direction in which the surface looks. For a ball, it points from the center to the outside.
- `light`: the direction to the lamp.

```text
brightness = nx·lx + ny·ly + nz·lz        1 = directly to the light
                                          0 = light from the side
                                          negative = from behind: no light, so 0
```

### Your task

Write `brightness`. In the first test, a lamp moves around the ball. With this and some patience, you could calculate a whole film.
