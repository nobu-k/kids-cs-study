Films do not draw lines. They ask for each dot of the picture: what do I see there? A **ray** starts at your eye, goes through this dot, and you
calculate what it hits first. This is called *ray tracing*.

Your eye is at `(0, 0, 0)`. The ray goes into the direction `(dx, dy, dz)`, which has the length 1. The ball has its center at `(x, y, z)`. With two
helpers, the answer is short:

```text
b = dx·x + dy·y + dz·z
c = x·x + y·y + z·z - radius·radius

b·b - c < 0         the ray misses the ball
otherwise           it hits the ball at the distance  b - √(b·b - c)
```

### Your task

Write `hit_ball`. It returns the distance, or `None`. The ball is always in front of you.
