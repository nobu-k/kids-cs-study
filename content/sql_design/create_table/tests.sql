-- @test rooms can be stored
-- @then INSERT INTO room (id, name, seats) VALUES (1, 'Reading room', 20), (2, 'Cellar', NULL);
-- @check SELECT id, name, seats FROM room;
-- @expect
-- id | name         | seats
-- 1  | Reading room | 20
-- 2  | Cellar       | NULL

-- @test a room needs a name
-- @refuse INSERT INTO room (id, name, seats) VALUES (3, NULL, 5);

-- @test every room has its own number
-- @then INSERT INTO room (id, name) VALUES (1, 'Reading room');
-- @refuse INSERT INTO room (id, name) VALUES (1, 'Cellar');
