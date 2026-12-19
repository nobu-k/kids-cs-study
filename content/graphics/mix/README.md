How do you get from black to white, or from one place to another, in a smooth way? With a mixture:

```text
mix(10, 20, 0.0)   =  10
mix(10, 20, 0.3)   =  13
mix(10, 20, 1.0)   =  20
```

This small function is everywhere: in animations, in color gradients, and when a photo is enlarged.

### Your task

Write `mix`. The `part` says how far you have gone from `first` to `second`.

The first test uses only this function. It knows the brightness of the four corners, and calculates all cells between them.
