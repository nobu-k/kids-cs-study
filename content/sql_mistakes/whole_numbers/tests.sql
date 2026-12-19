-- @test most of them are back
-- @expect
-- percent
-- 83

-- @test exactly a half
DELETE FROM loan WHERE id NOT IN (1, 10);
-- @expect
-- percent
-- 50
