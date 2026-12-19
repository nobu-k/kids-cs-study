--: begin
SELECT name, alibi.shop
FROM alibi
JOIN person ON person.id = alibi.person_id
LEFT JOIN receipt ON receipt.person_id = alibi.person_id AND receipt.shop = alibi.shop
WHERE receipt.person_id IS NULL;
--: end
