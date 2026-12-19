-- @test doubtful alibis
-- @expect
-- name | shop
-- Finn | cinema
-- Jaro | café

-- @test one receipt is found
INSERT INTO receipt VALUES (6, 'cinema', 'ticket');
-- @expect
-- name | shop
-- Jaro | café
