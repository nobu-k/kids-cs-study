-- @test books and loans
-- @expect
-- name           | … | …
-- Jane Austen    | 2 | 2
-- Jules Verne    | 2 | 1
-- Mary Shelley   | 1 | 3
-- H. G. Wells    | 2 | 4
-- Natsume Soseki | 2 | 1
-- Leo Tolstoy    | 2 | 1

-- @test without loans
DELETE FROM loan;
-- @expect
-- name           | … | …
-- Jane Austen    | 2 | 0
-- Jules Verne    | 2 | 0
-- Mary Shelley   | 1 | 0
-- H. G. Wells    | 2 | 0
-- Natsume Soseki | 2 | 0
-- Leo Tolstoy    | 2 | 0
