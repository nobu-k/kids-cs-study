--: begin
SELECT day, number - LAG(number) OVER (ORDER BY day) FROM visitor;
--: end
