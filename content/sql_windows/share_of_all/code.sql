--: begin
SELECT day, ROUND(100.0 * number / SUM(number) OVER ()) FROM visitor;
--: end
