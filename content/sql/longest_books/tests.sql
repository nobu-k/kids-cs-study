-- @test the top three
-- @expect in order
-- title                 | pages
-- War and Peace         | 1225
-- Anna Karenina         | 864
-- The Mysterious Island | 723

-- @test a new longest book
INSERT INTO book VALUES (13, 'The Endless Book', NULL, 'novel', 2010, 4000);
-- @expect in order
-- title            | pages
-- The Endless Book | 4000
-- War and Peace    | 1225
-- Anna Karenina    | 864
