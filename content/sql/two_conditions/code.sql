--: begin
SELECT title FROM book
WHERE genre = 'science fiction' AND (year < 1850 OR pages < 150);
--: end
