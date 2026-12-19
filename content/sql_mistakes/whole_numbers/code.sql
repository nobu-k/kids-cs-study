--: bug
SELECT COUNT(returned) / COUNT(*) * 100 AS percent FROM loan;
--: begin
SELECT ROUND(100.0 * COUNT(returned) / COUNT(*)) AS percent FROM loan;
--: end
