-- Add up migration script here
CREATE TABLE users (
    user_id BIGSERIAL PRIMARY KEY,
    username VARCHAR
);
