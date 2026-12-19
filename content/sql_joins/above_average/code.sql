--: begin
SELECT title, pages FROM book
WHERE pages > (SELECT AVG(pages) FROM book)
ORDER BY pages DESC;
--: end
