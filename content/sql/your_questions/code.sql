-- The newest books.
SELECT title, year FROM book ORDER BY year DESC LIMIT 3;

-- How long do people read a book? julianday returns the number of a day.
SELECT member_id, ROUND(AVG(julianday(returned) - julianday(lent))) AS days
FROM loan
WHERE returned IS NOT NULL
GROUP BY member_id;
