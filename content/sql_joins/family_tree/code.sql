WITH RECURSIVE found AS (
    SELECT id, name FROM member WHERE invited_by = 1
    UNION
    --: begin
    SELECT member.id, member.name
    FROM member JOIN found ON member.invited_by = found.id
    --: end
)
SELECT name FROM found;
