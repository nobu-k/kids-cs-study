WITH RECURSIVE holder AS (
    SELECT 10 AS id
    UNION
    --: begin
    SELECT handover.to_id FROM handover JOIN holder ON handover.from_id = holder.id
    --: end
)
SELECT name FROM holder JOIN person ON person.id = holder.id;
