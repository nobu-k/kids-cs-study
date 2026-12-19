--: begin
UPDATE loan SET returned = '2024-04-20'
WHERE book_id = 1 AND member_id = 6 AND returned IS NULL;
--: end
