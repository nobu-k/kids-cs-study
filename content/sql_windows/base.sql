--: provided The tables of the library: author, book, member and loan
--: include ../shared/library.sql

--: provided The visitors of the library on ten days
CREATE TABLE visitor (
    day TEXT PRIMARY KEY,
    number INTEGER NOT NULL
);
INSERT INTO visitor VALUES
    ('2024-04-01', 12),
    ('2024-04-02', 8),
    ('2024-04-03', 15),
    ('2024-04-04', 9),
    ('2024-04-05', 20),
    ('2024-04-06', 31),
    ('2024-04-07', 3),
    ('2024-04-08', 11),
    ('2024-04-09', 10),
    ('2024-04-10', 14);
-- @query

--: sections
