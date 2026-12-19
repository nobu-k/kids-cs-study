--: begin
SELECT title, name FROM book LEFT JOIN author ON author.id = book.author_id;
--: end
