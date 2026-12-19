A photo gets likes in Tokyo, Paris and Lima at the same time. Each city has a computer that counts. If they only exchanged their totals, some
likes would be counted twice, and others would disappear.

So each computer stores **one number per city**, and only increases its own:

```text
               Tokyo  Paris  Lima
Tokyo knows    [  9,    2,    0 ]
Paris knows    [  7,    5,    1 ]
merged         [  9,    5,    1 ]         15 likes
```

Whenever two computers talk to each other, they **merge** their lists. After a while, all of them know everything.

### Your task

Write `merge_counts`. It returns the merged list.
