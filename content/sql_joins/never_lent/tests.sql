-- @test never lent
-- @expect
-- title
-- Persuasion
-- The Mysterious Island
-- Kokoro
-- Anna Karenina
-- Beowulf

-- @test somebody borrows Kokoro
INSERT INTO loan VALUES (13, 9, 7, '2024-04-10', NULL);
-- @expect
-- title
-- Persuasion
-- The Mysterious Island
-- Anna Karenina
-- Beowulf
