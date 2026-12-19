--: begin
SELECT name, COUNT(*)
FROM phone_call JOIN person ON person.id = phone_call.caller_id
WHERE number = '555-0199'
GROUP BY person.id
HAVING COUNT(*) >= 2;
--: end
