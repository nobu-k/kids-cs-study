--: bug
SELECT player, points FROM game ORDER BY points DESC;
--: begin
SELECT player, points FROM game ORDER BY CAST(points AS INTEGER) DESC;
--: end
