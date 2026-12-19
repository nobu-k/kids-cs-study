-- @test longer than the average
-- @expect in order
-- title                 | pages
-- War and Peace         | 1225
-- Anna Karenina         | 864
-- The Mysterious Island | 723
-- Emma                  | 474

-- @test a huge book changes the average
INSERT INTO book VALUES (13, 'The Endless Book', NULL, 'novel', 2010, 9000);
-- @expect in order
-- title            | pages
-- The Endless Book | 9000
-- War and Peace    | 1225
