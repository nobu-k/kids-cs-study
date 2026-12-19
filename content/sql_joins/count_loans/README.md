How many books has each member borrowed? Gil has never borrowed any. The answer for Gil should be 0, and not a missing row. So you need
`LEFT JOIN`, and then a group for each member.

But be careful with `COUNT`:

```text
name   loan.id         COUNT(*) counts rows:          Gil 1   wrong!
Ana    1               COUNT(loan.id) leaves out NULL:  Gil 0
Ana    3
Gil    NULL
```

### Your task

Return the name of each member and the number of loans, also 0.

Two members could have the same name. So group by `member.id`.
