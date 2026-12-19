The result may contain calculations. `AS` gives them a name:

```sql
SELECT name, 1900 - born AS age_in_1900 FROM author;
```

Take care with the division: in SQLite and many other databases, a whole number divided by a whole number is a whole number again.

```text
474 / 40                  11
474 / 40.0                11.85
ROUND(474 / 40.0, 1)      11.9       one digit after the point
```

### Your task

Somebody reads 40 pages per hour. Return the title and the time for each book as `hours`, rounded to one digit.
