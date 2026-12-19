-- @test the library in three numbers
-- @expect
-- …  | …    | …
-- 12 | 1815 | 419

-- @test with two more books
INSERT INTO book VALUES (13, 'Dracula', NULL, 'novel', 1897, 418), (14, 'Dubliners', NULL, 'stories', 1914, 152);
-- @expect
-- …  | …    | …
-- 14 | 1815 | 400
