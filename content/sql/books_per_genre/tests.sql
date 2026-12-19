-- @test the genres
-- @expect
-- genre           | …
-- adventure       | 2
-- novel           | 6
-- poem            | 1
-- science fiction | 3

-- @test with two more books
INSERT INTO book VALUES (13, 'Dracula', NULL, 'novel', 1897, 418), (14, 'Dubliners', NULL, 'stories', 1914, 152);
-- @expect
-- genre           | …
-- adventure       | 2
-- novel           | 7
-- poem            | 1
-- science fiction | 3
-- stories         | 1
