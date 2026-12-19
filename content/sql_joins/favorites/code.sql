WITH counts AS (
    SELECT book_id, COUNT(*) AS loans FROM loan GROUP BY book_id
)
--: begin
SELECT title, loans
FROM counts JOIN book ON book.id = counts.book_id
WHERE loans = (SELECT MAX(loans) FROM counts);
--: end
