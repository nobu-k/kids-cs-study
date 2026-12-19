--: bug
SELECT COUNT(*) FROM page_view WHERE substr(day, 1, 7) = '2024-03';
--: begin
SELECT COUNT(*) FROM page_view WHERE day >= '2024-03-01' AND day < '2024-04-01';
--: end
