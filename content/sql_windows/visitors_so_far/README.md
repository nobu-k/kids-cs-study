With `ORDER BY` in the window, a row sees only the rows **up to itself**. So a sum grows from row to row:

```text
day     number    SUM(number) OVER (ORDER BY day)
1       12        12
2        8        20      12 + 8
3       15        35      12 + 8 + 15
```

Without windows, you would need a query inside of the query, which adds up everything again for each row: O(n²).

### Your task

Return the day, the number of visitors, and the number of all visitors so far.

### Where it is used

The balance of an account after each payment, the distance after each day of a journey, or the battery of a phone.
