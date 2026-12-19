-- @test the countries
-- @expect in order
-- country
-- England
-- France
-- Japan
-- Russia
-- Sweden

-- @test one more author
INSERT INTO author VALUES (8, 'Karel Čapek', 'Bohemia', 1890), (9, 'Mori Ogai', 'Japan', 1862);
-- @expect in order
-- country
-- Bohemia
-- England
-- France
-- Japan
-- Russia
-- Sweden
