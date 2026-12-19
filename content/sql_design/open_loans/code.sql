--: begin
CREATE VIEW open_loan AS
SELECT title, name
FROM loan
JOIN book ON book.id = loan.book_id
JOIN member ON member.id = loan.member_id
WHERE returned IS NULL;
--: end
