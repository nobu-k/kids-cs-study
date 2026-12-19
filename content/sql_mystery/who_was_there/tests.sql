-- @test in the museum
-- @expect
-- name
-- Ada
-- Bela
-- Jaro
-- Finn
-- Gita
-- Caro
-- Ines
-- Lia
-- Dario

-- @test at the borders
DELETE FROM visit; INSERT INTO visit VALUES (1, '16:00', '17:00'), (2, '18:00', '19:00'), (3, '16:59', '17:01'), (4, '17:59', '18:01');
-- @expect
-- name
-- Caro
-- Dario
