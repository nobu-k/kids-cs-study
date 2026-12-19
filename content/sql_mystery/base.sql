--: baseline The notebook of the detective: seven tables
CREATE TABLE report (id INTEGER PRIMARY KEY, day TEXT, place TEXT, text TEXT);
CREATE TABLE person (id INTEGER PRIMARY KEY, name TEXT, shoe_size INTEGER);
CREATE TABLE club_member (person_id INTEGER, club TEXT);
-- Who was in the museum on that day, from when until when?
CREATE TABLE visit (person_id INTEGER, came TEXT, gone TEXT);
CREATE TABLE phone_call (caller_id INTEGER, number TEXT, day TEXT);
-- What people say about where they were, and what shops have written down.
CREATE TABLE alibi (person_id INTEGER, shop TEXT);
CREATE TABLE receipt (person_id INTEGER, shop TEXT, article TEXT);
-- Somebody gives a bag to somebody else.
CREATE TABLE handover (from_id INTEGER, to_id INTEGER);
--: provided The data
INSERT INTO report VALUES
    (1, '2024-05-16', 'museum', 'A window was open all night.'),
    (2, '2024-05-17', 'kitchen', 'Somebody has eaten the cake.'),
    (3, '2024-05-17', 'museum', 'The golden cup was there at 17:00, and gone at 18:00.'),
    (4, '2024-05-17', 'garden', 'The cat is back.'),
    (5, '2024-05-18', 'museum', 'There are many journalists.');
INSERT INTO person VALUES
    (1, 'Ada', 38), (2, 'Bela', 42), (3, 'Caro', 42), (4, 'Dario', 42), (5, 'Elin', 42), (6, 'Finn', 44),
    (7, 'Gita', 42), (8, 'Hugo', 42), (9, 'Ines', 36), (10, 'Jaro', 42), (11, 'Kim', 42), (12, 'Lia', 39);
INSERT INTO club_member VALUES
    (1, 'orchestra'), (2, 'orchestra'), (2, 'chess'), (3, 'orchestra'), (4, 'chess'), (5, 'orchestra'),
    (6, 'football'), (7, 'orchestra'), (8, 'orchestra'), (8, 'chess'), (10, 'orchestra'), (10, 'football'), (12, 'chess');
INSERT INTO visit VALUES
    (11, '09:00', '12:00'), (5, '15:00', '16:55'), (1, '16:00', '17:30'), (2, '16:30', '17:10'),
    (10, '16:50', '18:10'), (6, '17:00', '17:40'), (7, '17:05', '19:00'), (3, '17:20', '17:50'),
    (9, '17:30', '17:45'), (12, '17:40', '18:00'), (4, '17:55', '18:20'), (8, '18:05', '18:30');
INSERT INTO phone_call VALUES
    (3, '555-0199', '2024-05-02'), (10, '555-0199', '2024-05-03'), (5, '555-0199', '2024-05-04'),
    (2, '555-0123', '2024-05-06'), (5, '555-0199', '2024-05-06'), (7, '555-0199', '2024-05-08'),
    (10, '555-0199', '2024-05-09'), (2, '555-0123', '2024-05-10'), (5, '555-0199', '2024-05-11'),
    (3, '555-0199', '2024-05-14'), (10, '555-0199', '2024-05-16'), (6, '555-0150', '2024-05-16');
INSERT INTO alibi VALUES
    (2, 'bakery'), (3, 'café'), (6, 'cinema'), (7, 'bakery'), (10, 'café'), (12, 'cinema');
INSERT INTO receipt VALUES
    (2, 'bakery', 'bread'), (3, 'café', 'tea'), (4, 'café', 'cake'), (7, 'bakery', 'bread'), (7, 'bakery', 'cake'),
    (10, 'cinema', 'popcorn'), (12, 'cinema', 'ticket');
INSERT INTO handover VALUES (10, 8), (4, 2), (8, 12), (2, 6), (12, 9);
-- @query

--: sections
