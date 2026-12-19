Now the garbage can be removed. The garbage collector goes through the **whole** memory, and removes all objects that are
not marked. Both steps together are called *mark and sweep*.

The program has to wait while this happens. In some old games, you could see it: the picture stood still for a moment.

### Your task

Write `sweep`. It removes all objects from `memory` that the roots do not lead to, and returns how many it has removed.
