-- @test thick books
-- @expect
-- title                 | pages
-- The Mysterious Island | 723
-- War and Peace         | 1225
-- Anna Karenina         | 864

-- @test exactly 500 pages are not enough
INSERT INTO book VALUES (13, 'Five Hundred', NULL, 'novel', 2001, 500), (14, 'One More', NULL, 'novel', 2002, 501);
-- @expect
-- title                 | pages
-- The Mysterious Island | 723
-- War and Peace         | 1225
-- Anna Karenina         | 864
-- One More              | 501
