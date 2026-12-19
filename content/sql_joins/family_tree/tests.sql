-- @test because of Ana
-- @expect
-- name
-- Ben
-- Cem
-- Dora
-- Emil
-- Fay

-- @test a longer chain
INSERT INTO member VALUES (8, 'Hana', 'Rome', 2024, 6), (9, 'Igor', 'Rome', 2024, 8), (10, 'Jo', 'Rome', 2024, 7);
-- @expect
-- name
-- Ben
-- Cem
-- Dora
-- Emil
-- Fay
-- Hana
-- Igor
