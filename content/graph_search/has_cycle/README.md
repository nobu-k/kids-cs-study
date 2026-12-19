A **cycle** is a way that leads back to the node where it began. If task A has to wait for B, B for
C, and C for A, none of them can ever start.

Is it a cycle if the search comes to a node that it has visited before? No, not always:

```text
0 ---> 1               0 ---> 1
|      |               ^      |
v      v               |      v
2 ---> 3               3 <--- 2

two ways to 3,         a cycle
but no cycle
```

It is a cycle only if the known node is on the **current way**, i.e. its visit has not ended yet. So
each node has one of three states:

- **new**: not visited yet;
- **active**: the visit has begun, and the search is still somewhere behind it;
- **done**: everything behind it has been visited, and there was no cycle.

If an edge leads to an *active* node, there is a cycle.

### Your task

`has_cycle` is provided. It calls `finds_cycle` (`_finds_cycle` in Python) for each node that is
still new. This is the method to write: it visits a node and returns whether there is a cycle behind
it. Change the state when the visit begins and when it ends.

### Cost

O(n + e) for n nodes and e edges.

### Where it is used

In spreadsheets, a formula must not depend on itself. Build tools such as Bazel reject a target that
needs itself, directly or through others.
