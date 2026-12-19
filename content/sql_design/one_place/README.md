Somebody has written all courses into one table:

```text
course    title    teacher   phone
          Chess    Kim       555-01
          Go       Kim       555-01
          Poetry   Lou       555-02
```

When Kim gets a new phone, several rows must change. If one is forgotten, there are two numbers, and nobody knows which one is right. And if the
last course of Lou is deleted, the number of Lou is lost.

The cure is called **normalization**: everything is stored at one place only.

### Your task

Write three statements:

1. Create the table `teacher` with `name` (`TEXT PRIMARY KEY`) and `phone`.
2. Fill it. `INSERT INTO … SELECT …` inserts the result of a query. Each teacher should be there once.
3. Remove the column from the old table: `ALTER TABLE course DROP COLUMN phone;`
