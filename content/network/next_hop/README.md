Between you and a server are about ten **routers**. None of them knows the whole way. Each one only looks at the address and
decides who gets the packet next. Its table contains the **beginnings** of addresses:

```text
beginning     next
""            Paris          everything that is not listed below
"10."         Berlin
"10.7."       Hamburg

10.7.0.5      fits all three. The longest one wins:  Hamburg
10.9.1.1      Berlin
99.1.2.3      Paris
```

### Your task

Write `next_hop`. The table is a list of pairs. Return the name that belongs to the **longest** beginning that fits. (Real
routers compare bits instead of characters, and use a trie for it.)
