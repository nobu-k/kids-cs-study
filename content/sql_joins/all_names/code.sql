--: begin
SELECT name, 'author' AS kind FROM author
UNION ALL
SELECT name, 'member' FROM member
ORDER BY name;
--: end
