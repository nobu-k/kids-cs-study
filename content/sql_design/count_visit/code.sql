--: begin
INSERT INTO visit (day, number) VALUES ('2024-04-01', 1)
ON CONFLICT (day) DO UPDATE SET number = number + 1;
--: end
