CREATE TRIGGER remember_move AFTER UPDATE OF town ON member
BEGIN
    --: begin
    INSERT INTO moved VALUES (old.id, old.town, new.town);
    --: end
END;
