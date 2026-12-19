CREATE TABLE author (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    country TEXT NOT NULL,
    born INTEGER NOT NULL
);
INSERT INTO author VALUES
    (1, 'Jane Austen', 'England', 1775),
    (2, 'Jules Verne', 'France', 1828),
    (3, 'Mary Shelley', 'England', 1797),
    (4, 'H. G. Wells', 'England', 1866),
    (5, 'Natsume Soseki', 'Japan', 1867),
    (6, 'Leo Tolstoy', 'Russia', 1828),
    (7, 'Selma Lagerlöf', 'Sweden', 1858);

-- Nobody knows who wrote Beowulf, and when. Unknown values are NULL.
CREATE TABLE book (
    id INTEGER PRIMARY KEY,
    title TEXT NOT NULL,
    author_id INTEGER REFERENCES author (id),
    genre TEXT NOT NULL,
    year INTEGER,
    pages INTEGER NOT NULL
);
INSERT INTO book VALUES
    (1, 'Emma', 1, 'novel', 1815, 474),
    (2, 'Persuasion', 1, 'novel', 1817, 249),
    (3, 'Around the World in Eighty Days', 2, 'adventure', 1872, 252),
    (4, 'The Mysterious Island', 2, 'adventure', 1875, 723),
    (5, 'Frankenstein', 3, 'science fiction', 1818, 280),
    (6, 'The Time Machine', 4, 'science fiction', 1895, 118),
    (7, 'The War of the Worlds', 4, 'science fiction', 1898, 287),
    (8, 'Botchan', 5, 'novel', 1906, 184),
    (9, 'Kokoro', 5, 'novel', 1914, 248),
    (10, 'War and Peace', 6, 'novel', 1869, 1225),
    (11, 'Anna Karenina', 6, 'novel', 1878, 864),
    (12, 'Beowulf', NULL, 'poem', NULL, 120);

CREATE TABLE member (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    town TEXT,
    joined INTEGER NOT NULL,  -- the year
    invited_by INTEGER REFERENCES member (id)
);
INSERT INTO member VALUES
    (1, 'Ana', 'Porto', 2021, NULL),
    (2, 'Ben', 'Oslo', 2021, 1),
    (3, 'Cem', 'Izmir', 2022, 1),
    (4, 'Dora', 'Porto', 2022, 2),
    (5, 'Emil', 'Oslo', 2023, 4),
    (6, 'Fay', 'Porto', 2024, 4),
    (7, 'Gil', NULL, 2024, NULL);

-- A book that somebody still has was returned at the time NULL.
CREATE TABLE loan (
    id INTEGER PRIMARY KEY,
    book_id INTEGER NOT NULL REFERENCES book (id),
    member_id INTEGER NOT NULL REFERENCES member (id),
    lent TEXT NOT NULL,
    returned TEXT
);
INSERT INTO loan VALUES
    (1, 5, 1, '2024-01-08', '2024-01-20'),
    (2, 6, 2, '2024-01-10', '2024-01-15'),
    (3, 1, 1, '2024-01-20', '2024-02-11'),
    (4, 10, 3, '2024-02-01', '2024-04-30'),
    (5, 6, 4, '2024-02-03', '2024-02-09'),
    (6, 3, 2, '2024-02-14', '2024-03-01'),
    (7, 5, 4, '2024-02-20', '2024-03-12'),
    (8, 8, 5, '2024-03-02', '2024-03-09'),
    (9, 6, 1, '2024-03-05', '2024-03-07'),
    (10, 1, 6, '2024-03-15', NULL),
    (11, 7, 2, '2024-03-20', '2024-04-02'),
    (12, 5, 6, '2024-04-03', NULL);
