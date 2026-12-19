WITH numbered AS (
    --: begin
    SELECT genre, title, ROW_NUMBER() OVER (PARTITION BY genre ORDER BY pages DESC) AS place
    FROM book
    --: end
)
SELECT genre, title FROM numbered WHERE place = 1;
