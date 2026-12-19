--: begin
SELECT day, number, SUM(number) OVER (ORDER BY day) FROM visitor;
--: end
