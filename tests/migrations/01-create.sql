-- CREATE EXTENSION IF NOT EXISTS postgis;

CREATE TABLE Events (
    ID              SERIAL,
    title           TEXT,
    description     TEXT,
    status_ID       INT,
    user_ID         INT,
    location_ID     INT,
    organizer_ID    INT,
    latitude        double precision,
    longitude       double precision,
    start_datetime  TIMESTAMP WITH TIME ZONE,
    end_datetime    TIMESTAMP WITH TIME ZONE,
    image_path      TEXT,
    -- location        geography(POINT, 4326),
    location geography(Point, 4326) GENERATED ALWAYS AS (
        ST_SetSRID(ST_MakePoint(longitude, latitude), 4326)
    ) STORED
);

CREATE TABLE Event_Statuses (
    ID              SERIAL,
    name            TEXT
);

CREATE TABLE Categories (
    ID              SERIAL,
    name            TEXT
);

CREATE TABLE Event_Categories (
    ID              SERIAL,
    event_ID        INT,
    category_ID     INT
);

CREATE TABLE Locations (
    ID              SERIAL,
    address         TEXT,
    latitude        double precision,
    longitude       double precision
);

-- CREATE TABLE Event_Subscriptions (
--     ID              SERIAL,
--     Event_ID        INT,
--     User_ID         INT
-- );

CREATE TABLE Category_Subscriptions (
    ID              SERIAL,
    category_ID     INT,
    user_ID         INT
);

CREATE TABLE Location_Subscriptions (
    ID              SERIAL,
    location_ID     INT,
    user_ID         INT
);

CREATE TABLE Organizer_Subscriptions (
    ID              SERIAL,
    organizer_ID    INT,
    user_ID         INT
);

CREATE TABLE Users (
    ID                  SERIAL,
    role_ID             INT,
    first_name          TEXT,
    last_name           TEXT,
    email               TEXT,
    phone               TEXT,
    tg_account          TEXT,
    rating			    INT,
    password_hash       TEXT,
    password_created    TIMESTAMP WITH TIME ZONE
);

CREATE TABLE Notifications (
    ID              SERIAL,
    user_ID         INT,
    event_ID        INT,
    created_at      TIMESTAMP WITH TIME ZONE
);

CREATE TABLE Roles (
    ID              SERIAL,
    Name            TEXT
);

CREATE TABLE Organizers (
    ID              SERIAL,
    name            TEXT,
    email           TEXT,
    phone           TEXT,
    tg_account      TEXT
);

CREATE TABLE ad_agent_requests (
    ID              SERIAL,
    user_ID         INT,
    created_at      TIMESTAMP WITH TIME ZONE
);
