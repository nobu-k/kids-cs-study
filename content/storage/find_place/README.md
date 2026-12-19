A disk is read in blocks of a fixed size, e.g. 8192 bytes. A database calls them **pages**. How should rows of different lengths be arranged
on a page? Most databases do it like this:

```text
| slot 0 | slot 1 | slot 2 |      free      | row 2 | row 1 | row 0 |
0        4        8        12                                        page_size
```

- The rows are packed from the **end** of the page.
- For each row, there is a **slot** of 4 bytes at the beginning: where the row starts, and how long it is.

Both sides grow until they meet. An index refers to "page 7, slot 1". So the row can move on its page, and only the slot changes.

### Your task

Write `find_place`. `slots` are the pairs of start and length of the rows on the page. Where does a new row with `length` bytes start? If there
is no room for the row **and its slot**, return `None`.
