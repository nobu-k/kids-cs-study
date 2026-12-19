--: begin
SELECT book_id, member_id FROM loan WHERE returned IS NULL;
--: end
