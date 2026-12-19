-- @test science fiction
-- @expect
-- title
-- Frankenstein
-- The Time Machine

-- @test other genres do not count
INSERT INTO book VALUES (13, 'Old Poem', NULL, 'poem', 1700, 90), (14, 'Utopia', NULL, 'science fiction', 1516, 160);
-- @expect
-- title
-- Frankenstein
-- The Time Machine
-- Utopia
