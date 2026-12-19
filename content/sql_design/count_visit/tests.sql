-- @test the day exists
-- @check SELECT day, number FROM visit;
-- @expect
-- day        | number
-- 2024-04-01 | 13

-- @test a new day
DELETE FROM visit;
-- @check SELECT day, number FROM visit;
-- @expect
-- day        | number
-- 2024-04-01 | 1
