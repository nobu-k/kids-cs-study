CREATE VIEW present AS
SELECT person_id FROM visit WHERE came < '18:00' AND gone > '17:00';

--: begin
SELECT name
FROM person JOIN club_member ON club_member.person_id = person.id
WHERE shoe_size = 42 AND club = 'orchestra' AND id IN (SELECT person_id FROM present);
--: end
