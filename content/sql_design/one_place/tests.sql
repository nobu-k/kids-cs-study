-- @test the teachers
-- @check SELECT name, phone FROM teacher;
-- @expect
-- name | phone
-- Kim  | 555-01
-- Lou  | 555-02

-- @test the courses have two columns now
-- @check SELECT * FROM course;
-- @expect
-- title  | teacher
-- Chess  | Kim
-- Go     | Kim
-- Poetry | Lou
-- Logic  | Kim
-- Drama  | Lou

-- @test a third teacher
INSERT INTO course VALUES ('Magic', 'Max', '555-03');
-- @check SELECT name, phone FROM teacher;
-- @expect
-- name | phone
-- Kim  | 555-01
-- Lou  | 555-02
-- Max  | 555-03
