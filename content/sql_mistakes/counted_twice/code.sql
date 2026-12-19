--: bug
SELECT name, COUNT(book.id), COUNT(loan.id)
FROM author
JOIN book ON book.author_id = author.id
LEFT JOIN loan ON loan.book_id = book.id
GROUP BY author.id;
--: begin
SELECT name, COUNT(DISTINCT book.id), COUNT(loan.id)
FROM author
JOIN book ON book.author_id = author.id
LEFT JOIN loan ON loan.book_id = book.id
GROUP BY author.id;
--: end
