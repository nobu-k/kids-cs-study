-- @test the longest books
-- @expect
-- genre           | title
-- adventure       | The Mysterious Island
-- novel           | War and Peace
-- poem            | Beowulf
-- science fiction | The War of the Worlds

-- @test a longer poem
INSERT INTO book VALUES (13, 'Odyssey', NULL, 'poem', NULL, 541);
-- @expect
-- genre           | title
-- adventure       | The Mysterious Island
-- novel           | War and Peace
-- poem            | Odyssey
-- science fiction | The War of the Worlds
