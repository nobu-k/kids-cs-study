The number of visitors jumps up and down. An average over the **last three days** shows whether the library becomes more popular. `ROWS` says
how far a row can see:

```text
OVER (ORDER BY day ROWS BETWEEN 2 PRECEDING AND CURRENT ROW)

12            12.0
 8            10.0       (12 + 8) / 2
15   |        11.7       (12 + 8 + 15) / 3
 9   |        10.7       (8 + 15 + 9) / 3      the window has moved on
20   |        14.7
```

### Your task

Return the day and the average of this day and the two days before, rounded to one digit with `ROUND(…, 1)`.

### You know this already

It is the **sliding window** from the topic Array techniques. The database moves it along in the same way.
