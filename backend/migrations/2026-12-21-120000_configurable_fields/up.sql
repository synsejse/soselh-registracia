-- Fields of study (odbory) get their own table so they can be managed
-- from the admin UI. Codes may now be up to 20 characters long.
CREATE TABLE fields (
    id INTEGER AUTO_INCREMENT PRIMARY KEY,
    code VARCHAR(20) NOT NULL,
    name VARCHAR(100) NOT NULL,
    UNIQUE KEY uq_fields_code (code)
);

-- Carry over every field that existing sessions use
INSERT INTO fields (code, name)
SELECT field_code, MIN(field_name) FROM sessions GROUP BY field_code;

ALTER TABLE sessions ADD COLUMN field_id INTEGER NULL AFTER id;

UPDATE sessions s JOIN fields f ON f.code = s.field_code SET s.field_id = f.id;

ALTER TABLE sessions
    MODIFY field_id INTEGER NOT NULL,
    ADD CONSTRAINT fk_sessions_field FOREIGN KEY (field_id) REFERENCES fields(id),
    DROP INDEX idx_field_code,
    DROP COLUMN field_code,
    DROP COLUMN field_name;

-- Admin logins used to never expire. Invalidate all of them once;
-- new logins get an expiry time.
DELETE FROM admin_sessions;
