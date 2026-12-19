-- @test the favorites
-- @expect
-- title            | loans
-- Frankenstein     | 3
-- The Time Machine | 3

-- @test Emma wins alone
INSERT INTO loan VALUES (13, 1, 7, '2024-04-10', NULL), (14, 1, 7, '2024-04-20', NULL);
-- @expect
-- title | loans
-- Emma  | 4
