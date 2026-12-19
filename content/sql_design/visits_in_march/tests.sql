-- @test visits in March
-- @expect
-- …
-- 861
-- @steps 8000

-- @test the last day of March
DELETE FROM page_view; INSERT INTO page_view VALUES (1, 1, '2024-02-29', 5), (2, 1, '2024-03-01', 5), (3, 1, '2024-03-31', 5), (4, 1, '2024-04-01', 5), (5, 1, '2023-03-05', 5);
-- @expect
-- …
-- 2
