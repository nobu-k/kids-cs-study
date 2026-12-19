--: begin
SELECT name, COUNT(loan.id)
FROM member LEFT JOIN loan ON loan.member_id = member.id
GROUP BY member.id;
--: end
