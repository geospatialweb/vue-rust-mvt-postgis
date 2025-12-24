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
    '$argon2id$v=19$m=19456,t=2,p=1$bnVMV1RsQVpxTks5c3hNQQ$r4g+fMtNBV5srD2zgiVsTU/8EkWREGgy6epi7Ux6d+c',
    'user'
  );
CREATE TABLE office (
  id SERIAL PRIMARY KEY,
  name TEXT NOT NULL,
  description TEXT NOT NULL,
  geom GEOMETRY NOT NULL
);
ALTER TABLE office
ADD CONSTRAINT office_name_unique UNIQUE (name);
INSERT into office (name, description, geom)
VALUES (
    'Frontenac Arch Biosphere Office',
    '19 Reynolds Road, Lansdowne, ON. Open Monday to Friday 8:30am - 4:30pm',
    ST_GeomFromText('POINT(-76.011422 44.384362)', 4326)
  );
