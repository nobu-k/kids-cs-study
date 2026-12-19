-- @test in March
-- @expect
-- …
-- 5

-- @test at midnight
INSERT INTO entrance (time) VALUES ('2024-03-31 23:59'), ('2024-04-01 00:00'), ('2024-03-01 00:00');
-- @expect
-- …
-- 7
