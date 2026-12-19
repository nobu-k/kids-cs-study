Where do the tables come from? Nobody writes them by hand. From time to time, each router tells its neighbors **how far** it is
to all destinations that it knows. The neighbors add the distance to the router, and compare:

```text
I know:            A: 0   B: 4
B tells me:        B: 0   C: 1   A: 4          the way to B costs 4

I know now:        A: 0   B: 4   C: 5          C through B: 4 + 1
```

After a few rounds, every router knows the shortest distances, although nobody has ever seen the whole map.

### Your task

Write `learn_routes`. `known` is your own dictionary, and `heard` the one of the neighbor. Improve `known`, and return
whether anything has changed. If nobody learns anything new anymore, the routers are done.
