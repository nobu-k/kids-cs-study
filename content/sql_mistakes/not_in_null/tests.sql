-- @test they have invited nobody
-- @expect
-- name
-- Cem
-- Emil
-- Fay
-- Gil

-- @test somebody new
INSERT INTO member VALUES (8, 'Hana', 'Rome', 2024, 7);
-- @expect
-- name
-- Cem
-- Emil
-- Fay
-- Hana
