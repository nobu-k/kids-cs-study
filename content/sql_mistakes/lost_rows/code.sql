--: bug
SELECT name, COUNT(loan.id)
FROM member LEFT JOIN loan ON loan.member_id = member.id
WHERE lent >= '2024-03-01'
GROUP BY member.id;
--: begin
SELECT name, COUNT(loan.id)
FROM member LEFT JOIN loan ON loan.member_id = member.id AND lent >= '2024-03-01'
GROUP BY member.id;
--: end
