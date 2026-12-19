--: provided The tables of the library: author, book, member and loan
--: include ../shared/library.sql

--: provided More tables: entrance and game
-- When somebody came into the library, to the minute.
CREATE TABLE entrance (
    id INTEGER PRIMARY KEY,
    time TEXT NOT NULL
);
INSERT INTO entrance (time) VALUES
    ('2024-02-29 17:55'), ('2024-03-01 09:10'), ('2024-03-15 12:00'), ('2024-03-30 10:20'),
    ('2024-03-31 10:05'), ('2024-03-31 16:40'), ('2024-04-01 09:00');

-- The results of a game. Somebody has chosen a strange type for the points.
CREATE TABLE game (
    player TEXT PRIMARY KEY,
    points TEXT NOT NULL
);
INSERT INTO game VALUES ('Ana', '95'), ('Ben', '120'), ('Cem', '1005'), ('Dora', '88'), ('Emil', '9');
-- @query

--: sections
