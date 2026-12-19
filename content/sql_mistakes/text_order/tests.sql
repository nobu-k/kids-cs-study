-- @test the winner comes first
-- @expect in order
-- player | points
-- Cem    | 1005
-- Ben    | 120
-- Ana    | 95
-- Dora   | 88
-- Emil   | 9

-- @test another player
INSERT INTO game VALUES ('Fay', '700');
-- @expect in order
-- player | points
-- Cem    | 1005
-- Fay    | 700
-- Ben    | 120
-- Ana    | 95
-- Dora   | 88
-- Emil   | 9
