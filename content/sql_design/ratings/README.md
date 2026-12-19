`CHECK` allows only values that fulfil a condition:

```sql
price INTEGER NOT NULL CHECK (price > 0)
```

And a primary key can consist of **several columns**. Then only the *combination* must be unique. It stands after the columns:

```sql
PRIMARY KEY (day, room_id)     -- each room once a day
```

### Your task

Members can rate books. Create the table `rating` with `book_id`, `member_id` and `stars`, all of them `INTEGER NOT NULL`. The rules are:

- There are 1 to 5 stars.
- Each member has only one rating for each book.
