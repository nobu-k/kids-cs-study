`AND`, `OR` and `NOT` combine conditions:

```sql
SELECT name FROM author WHERE country = 'England' AND born < 1800;
```

As in mathematics, where · comes before +, `AND` comes before `OR`. These two conditions are different:

```text
 a AND b  OR c       a and b are true, or c alone is enough
 a AND (b OR c)      a must be true, and one of the others
```

### Your task

Find old or short science fiction. Return the title of all books of the genre `'science fiction'` that are from before 1850 **or** have
less than 150 pages.
