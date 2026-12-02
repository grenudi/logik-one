-- A subject records are about: a part of the work or of this project (a subject of that id is replaced).
-- --id    string   a-short-name
-- --name  string   what it is called
-- --what  string   what it covers, in a line
DELETE FROM subjects WHERE id = $id;
INSERT INTO subjects (id, name, what) VALUES ($id, $name, $what);
