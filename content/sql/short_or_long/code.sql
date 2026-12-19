--: begin
SELECT title,
       CASE
           WHEN pages < 200 THEN 'short'
           WHEN pages < 600 THEN 'medium'
           ELSE 'long'
       END AS length
FROM book;
--: end
