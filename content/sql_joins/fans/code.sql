--: begin
SELECT name FROM member
WHERE id IN (
    SELECT member_id
    FROM loan JOIN book ON book.id = loan.book_id
    WHERE genre = 'science fiction'
);
--: end
