--: begin
DELETE FROM member WHERE id NOT IN (SELECT member_id FROM loan);
--: end
