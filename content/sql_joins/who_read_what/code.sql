--: begin
SELECT name, title
FROM loan
JOIN member ON member.id = loan.member_id
JOIN book ON book.id = loan.book_id
WHERE lent >= '2024-03-01';
--: end
