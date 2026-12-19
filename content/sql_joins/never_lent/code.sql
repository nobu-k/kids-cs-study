--: begin
SELECT title FROM book LEFT JOIN loan ON loan.book_id = book.id WHERE loan.id IS NULL;
--: end
