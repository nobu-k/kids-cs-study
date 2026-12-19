-- @test titles with The
-- @expect
-- title
-- The Mysterious Island
-- The Time Machine
-- The War of the Worlds

-- @test the word must be complete
INSERT INTO book VALUES (13, 'Theology for Cats', NULL, 'novel', 1990, 80), (14, 'The End', NULL, 'novel', 1991, 80), (15, 'Beyond The Sea', NULL, 'novel', 1992, 90);
-- @expect
-- title
-- The Mysterious Island
-- The Time Machine
-- The War of the Worlds
-- The End
