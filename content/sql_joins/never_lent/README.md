Which books has **nobody** ever borrowed? There is no row in the table `loan` that says so. The answer is in what is missing.

`LEFT JOIN` helps. A book without loans appears once, with NULL in the columns of `loan`. Keep exactly these rows:

```text
title          loan.id
Emma           3
Emma           10
Persuasion     NULL         <---  nobody has borrowed it
```

### Your task

Return the titles of the books that were never lent.

### Where it is used

Customers who have not ordered anything, files that nobody needs, employees without a department: many interesting questions are about
what is missing.
