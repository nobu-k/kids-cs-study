-- @test calls to the dealer
-- @expect
-- name | …
-- Caro | 2
-- Elin | 3
-- Jaro | 3

-- @test somebody else calls twice
INSERT INTO phone_call VALUES (9, '555-0199', '2024-05-01'), (9, '555-0199', '2024-05-02');
-- @expect
-- name | …
-- Caro | 2
-- Elin | 3
-- Ines | 2
-- Jaro | 3
