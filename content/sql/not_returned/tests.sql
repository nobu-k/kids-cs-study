-- @test books that somebody still has
-- @expect
-- book_id | member_id
-- 1       | 6
-- 5       | 6

-- @test one book comes back
UPDATE loan SET returned = '2024-05-01' WHERE id = 10;
-- @expect
-- book_id | member_id
-- 5       | 6
