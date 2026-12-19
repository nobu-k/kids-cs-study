--: begin
SELECT title, pages, RANK() OVER (ORDER BY pages DESC) FROM book;
--: end
