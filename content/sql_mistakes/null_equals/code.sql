--: bug
SELECT name FROM member WHERE invited_by = NULL;
--: begin
SELECT name FROM member WHERE invited_by IS NULL;
--: end
