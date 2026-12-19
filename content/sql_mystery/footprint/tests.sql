-- @test the suspects
-- @expect
-- name
-- Bela
-- Caro
-- Gita
-- Jaro

-- @test somebody has the wrong size
UPDATE person SET shoe_size = 41 WHERE id = 7;
-- @expect
-- name
-- Bela
-- Caro
-- Jaro
