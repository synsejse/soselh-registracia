ALTER TABLE sessions
    ADD COLUMN field_code VARCHAR(3) NOT NULL DEFAULT '' AFTER id,
    ADD COLUMN field_name VARCHAR(100) NOT NULL DEFAULT '' AFTER field_code;

UPDATE sessions s JOIN fields f ON f.id = s.field_id
SET s.field_code = LEFT(f.code, 3), s.field_name = f.name;

ALTER TABLE sessions DROP FOREIGN KEY fk_sessions_field;
ALTER TABLE sessions DROP COLUMN field_id, ADD INDEX idx_field_code (field_code);

DROP TABLE fields;
