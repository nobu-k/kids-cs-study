-- @test a reservation
-- @then INSERT INTO reservation (id, book_id, member_id) VALUES (1, 5, 7);
-- @check SELECT id, book_id, member_id FROM reservation;
-- @expect
-- id | book_id | member_id
-- 1  | 5       | 7

-- @test a book that does not exist
-- @refuse INSERT INTO reservation (id, book_id, member_id) VALUES (1, 99, 7);

-- @test a member who does not exist
-- @refuse INSERT INTO reservation (id, book_id, member_id) VALUES (1, 5, 99);

-- @test the book is missing
-- @refuse INSERT INTO reservation (id, member_id) VALUES (1, 7);

-- @test a reserved book cannot be deleted
-- @then INSERT INTO reservation (id, book_id, member_id) VALUES (1, 2, 7);
-- @refuse DELETE FROM book WHERE id = 2;
