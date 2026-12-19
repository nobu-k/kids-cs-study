--: begin
SELECT guest.name, host.name
FROM member AS guest JOIN member AS host ON host.id = guest.invited_by;
--: end
