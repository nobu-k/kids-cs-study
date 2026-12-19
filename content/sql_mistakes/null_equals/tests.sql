-- @test nobody has invited them
-- @expect
-- name
-- Ana
-- Gil

-- @test one more member
INSERT INTO member VALUES (8, 'Hana', 'Rome', 2024, NULL);
-- @expect
-- name
-- Ana
-- Gil
-- Hana
