`lower_left` repairs a node whose left side is too high. For the right side, everything is the other way
around. This mirror image is provided: `lower_right` (`_lower_right` in Python).

What is missing is the decision. A node may differ from perfect balance by **one** level, because otherwise a
tree with two elements would be impossible:

```text
height of the left side      2        2        2
height of the right side     2        1        0
                            fine     fine     too high: lower_left
```

### Your task

Write `rebalance` (`_rebalance` in Python). It is called when something below a node has changed,
and it returns the root of the repaired tree:

1. Update the height of the node. It may have changed, too.
2. If one side is more than one level higher than the other one, let `lower_left` or `lower_right` repair it.
3. If the node is balanced, return it as it is.

All methods that change the tree will call it for each node on their way back to the root.

### Cost

O(1).
