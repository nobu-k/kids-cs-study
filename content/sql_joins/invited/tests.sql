-- @test guests and hosts
-- @expect
-- name | name
-- Ben  | Ana
-- Cem  | Ana
-- Dora | Ben
-- Emil | Dora
-- Fay  | Dora

-- @test Gil invites somebody
INSERT INTO member VALUES (8, 'Hana', 'Rome', 2024, 7);
-- @expect
-- name | name
-- Ben  | Ana
-- Cem  | Ana
-- Dora | Ben
-- Emil | Dora
-- Fay  | Dora
-- Hana | Gil
