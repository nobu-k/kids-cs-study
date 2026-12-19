--: begin
SELECT title, name FROM book JOIN author ON author.id = book.author_id;
--: end
