--: begin
CREATE TABLE teacher (
    name TEXT PRIMARY KEY,
    phone TEXT NOT NULL
);
INSERT INTO teacher SELECT DISTINCT teacher, phone FROM course;
ALTER TABLE course DROP COLUMN phone;
--: end
