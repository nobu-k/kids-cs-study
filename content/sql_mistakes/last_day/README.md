How often did somebody come in March? The table `entrance` knows the day and the time.

```sql
SELECT COUNT(*) FROM entrance
WHERE time BETWEEN '2024-03-01' AND '2024-03-31';
```

But two people are missing: those who came on the last day.

```text
'2024-03-31'            the end of the range
'2024-03-31 10:05'      comes after it!
```

### Your task

Repair the query. It must find everybody who came in March, and nobody else.

### The half-open range

For times, always write "from the beginning of March, up to, but **not including**, the beginning of April". It works with days, minutes and microseconds, and you never have to know how many days
a month has.
