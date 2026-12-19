-- @test since March
-- @expect
-- name | title
-- Emil | Botchan
-- Ana  | The Time Machine
-- Fay  | Emma
-- Ben  | The War of the Worlds
-- Fay  | Frankenstein

-- @test one more loan
INSERT INTO loan VALUES (13, 9, 7, '2024-03-01', NULL), (14, 9, 7, '2024-02-29', NULL);
-- @expect
-- name | title
-- Emil | Botchan
-- Ana  | The Time Machine
-- Fay  | Emma
-- Ben  | The War of the Worlds
-- Fay  | Frankenstein
-- Gil  | Kokoro
