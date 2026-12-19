-- @test fans of science fiction
-- @expect
-- name
-- Ana
-- Ben
-- Dora
-- Fay

-- @test two members with the same name
INSERT INTO member VALUES (8, 'Ana', 'Rome', 2024, 2); INSERT INTO loan VALUES (13, 7, 8, '2024-04-10', NULL), (14, 5, 8, '2024-04-20', NULL);
-- @expect
-- name
-- Ana
-- Ben
-- Dora
-- Fay
-- Ana
