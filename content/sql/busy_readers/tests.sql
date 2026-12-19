-- @test at least three loans
-- @expect
-- member_id | …
-- 1         | 3
-- 2         | 3

-- @test somebody borrows a third book
INSERT INTO loan VALUES (13, 2, 6, '2024-04-10', NULL);
-- @expect
-- member_id | …
-- 1         | 3
-- 2         | 3
-- 6         | 3
