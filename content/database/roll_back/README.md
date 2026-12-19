You transfer 50 from Ana to Ben. First, Ana's account becomes smaller. Then there is an error, for example because Ben's account
is closed. Now 50 have disappeared!

Databases solve this with **transactions**: either all changes happen, or none. Before each change, the old value is written down:

```text
change            written down
Ana  100 -> 50    (Ana, 100)
error!            put everything back: Ana = 100
```

### Your task

Write `roll_back`. `changes` is the list of the pairs that were written down, the oldest one first. The old value is `None` if the
key was new. Undo everything in `data`.
