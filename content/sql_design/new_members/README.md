`INSERT` adds rows. Name the columns that you fill in:

```sql
INSERT INTO author (name, country, born) VALUES
    ('Karel Čapek', 'Bohemia', 1890),
    ('Mori Ogai', 'Japan', 1862);
```

Columns that you leave out become NULL. There is one exception: an `INTEGER PRIMARY KEY` gets the next free number.

### Your task

Two people have become members in 2024: **Hana** from Rome, whom nobody has invited, and **Ivo** from Izmir, who was invited by Cem. Add them in
this order. Do not write their `id`.
