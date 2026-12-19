--: begin
SELECT member_id, COUNT(*) FROM loan GROUP BY member_id HAVING COUNT(*) >= 3;
--: end
