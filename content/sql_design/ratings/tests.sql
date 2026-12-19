-- @test three ratings
-- @then INSERT INTO rating (book_id, member_id, stars) VALUES (5, 1, 5), (5, 4, 1), (6, 1, 3);
-- @check SELECT book_id, member_id, stars FROM rating;
-- @expect
-- book_id | member_id | stars
-- 5       | 1         | 5
-- 5       | 4         | 1
-- 6       | 1         | 3

-- @test 0 stars
-- @refuse INSERT INTO rating (book_id, member_id, stars) VALUES (5, 1, 0);

-- @test 6 stars
-- @refuse INSERT INTO rating (book_id, member_id, stars) VALUES (5, 1, 6);

-- @test a second opinion
-- @then INSERT INTO rating (book_id, member_id, stars) VALUES (5, 1, 5);
-- @refuse INSERT INTO rating (book_id, member_id, stars) VALUES (5, 1, 4);
