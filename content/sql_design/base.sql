--: provided The tables of the library: author, book, member and loan
--: include ../shared/library.sql

--: provided More tables: visit, course, moved and page_view (with 5000 rows)
CREATE TABLE visit (
    day TEXT PRIMARY KEY,
    number INTEGER NOT NULL
);
INSERT INTO visit VALUES ('2024-04-01', 12);

-- An old list in which somebody has written everything into one table.
CREATE TABLE course (
    title TEXT PRIMARY KEY,
    teacher TEXT NOT NULL,
    phone TEXT NOT NULL
);
INSERT INTO course VALUES
    ('Chess', 'Kim', '555-01'),
    ('Go', 'Kim', '555-01'),
    ('Poetry', 'Lou', '555-02'),
    ('Logic', 'Kim', '555-01'),
    ('Drama', 'Lou', '555-02');

-- Members who have moved to another town.
CREATE TABLE moved (
    member_id INTEGER NOT NULL,
    old_town TEXT,
    new_town TEXT
);

-- Who has looked at the web page of the library, when, and how long?
CREATE TABLE page_view (
    id INTEGER PRIMARY KEY,
    user INTEGER NOT NULL,
    day TEXT NOT NULL,
    seconds INTEGER NOT NULL
);
WITH RECURSIVE counter (i) AS (
    SELECT 1 UNION ALL SELECT i + 1 FROM counter WHERE i < 5000
)
INSERT INTO page_view
SELECT i, i * 37 % 100, date('2024-01-01', (i * 53 % 180) || ' days'), i * 7919 % 300
FROM counter;
CREATE INDEX view_day ON page_view (day);
-- @query

--: sections
