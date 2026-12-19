--: bug
SELECT COUNT(*) FROM entrance
WHERE time BETWEEN '2024-03-01' AND '2024-03-31';
--: begin
SELECT COUNT(*) FROM entrance
WHERE time >= '2024-03-01' AND time < '2024-04-01';
--: end
