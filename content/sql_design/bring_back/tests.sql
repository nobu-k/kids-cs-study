-- @test the book is back
-- @check SELECT id, returned FROM loan WHERE member_id = 6 OR book_id = 1;
-- @expect
-- id | returned
-- 3  | 2024-02-11
-- 10 | 2024-04-20
-- 12 | NULL

-- @test an old loan does not change
INSERT INTO loan VALUES (13, 1, 6, '2023-05-01', '2023-05-20');
-- @check SELECT id, returned FROM loan WHERE member_id = 6;
-- @expect
-- id | returned
-- 10 | 2024-04-20
-- 12 | NULL
-- 13 | 2023-05-20
