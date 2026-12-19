Were there more visitors than the day before? The answer needs two rows of the table. `LAG` returns a value from the row **before**, and
`LEAD` one from the row after:

```text
day     number    LAG(number) OVER (ORDER BY day)
1       12        NULL      there is no day before
2        8        12
3       15         8
```

### Your task

Return the day and the change: how many visitors more than the day before, or fewer, as a negative number. For the first day, it is NULL.
