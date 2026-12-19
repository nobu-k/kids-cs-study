--: bug
SELECT name FROM member
WHERE id NOT IN (SELECT invited_by FROM member);
--: begin
SELECT name FROM member
WHERE id NOT IN (SELECT invited_by FROM member WHERE invited_by IS NOT NULL);
--: end
