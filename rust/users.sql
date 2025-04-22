CREATE EXTENSION postgis;
SET TIME ZONE 'America/New_York';
CREATE TABLE users (
  id SERIAL PRIMARY KEY,
  username TEXT NOT NULL,
  password TEXT NOT NULL,
  role TEXT NOT NULL,
  created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP
);
ALTER TABLE users
ADD CONSTRAINT users_username_unique UNIQUE (username);
CREATE INDEX users_username_idx ON users (username);
INSERT into users (username, password, role)
VALUES (
    'foo@bar.com',
    'secretPassword,
    'user'
  );
