--: begin
SELECT name FROM visit JOIN person ON person.id = visit.person_id
WHERE came < '18:00' AND gone > '17:00';
--: end
