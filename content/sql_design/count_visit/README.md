The table `visit` has one row for each day with the number of visitors. Somebody comes in. Is it the first visit of this day, so that a row
must be added? Or is there a row already, whose number grows?

First looking and then writing is dangerous: between the two steps, another program can add the row. SQL does both in **one** statement:

```sql
INSERT INTO stock (article, pieces) VALUES ('pen', 5)
ON CONFLICT (article) DO UPDATE SET pieces = pieces + 5;
```

The conflict is the primary key: a second row with the same `article` is not allowed.

### Your task

Count **one** visit on the day `'2024-04-01'`. It must work whether the day is in the table or not.
