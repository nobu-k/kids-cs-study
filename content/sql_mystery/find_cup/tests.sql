-- @test the way of the bag
-- @expect
-- name
-- Jaro
-- Hugo
-- Lia
-- Ines

-- @test the bag goes on
INSERT INTO handover VALUES (9, 11), (11, 1);
-- @expect
-- name
-- Jaro
-- Hugo
-- Lia
-- Ines
-- Kim
-- Ada
