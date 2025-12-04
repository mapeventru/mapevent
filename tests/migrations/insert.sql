COPY event_statuses
FROM 'data/event_statuses.csv'
DELIMITER ','
CSV HEADER;
SELECT setval(pg_get_serial_sequence('event_statuses', 'id'), max(id)) FROM event_statuses;

COPY roles
FROM 'data/roles.csv'
DELIMITER ','
CSV HEADER;
SELECT setval(pg_get_serial_sequence('roles', 'id'), max(id)) FROM roles;

COPY users
FROM 'data/users.csv'
DELIMITER ','
CSV HEADER;
SELECT setval(pg_get_serial_sequence('users', 'id'), max(id)) FROM users;

COPY organizers
FROM 'data/organizers.csv'
DELIMITER ','
CSV HEADER;
SELECT setval(pg_get_serial_sequence('organizers', 'id'), max(id)) FROM organizers;

COPY organizer_subscriptions
FROM 'data/organizer_subscriptions.csv'
DELIMITER ','
CSV HEADER;
SELECT setval(pg_get_serial_sequence('organizer_subscriptions', 'id'), max(id)) FROM organizer_subscriptions;

COPY locations
FROM 'data/locations.csv'
DELIMITER ','
CSV HEADER;
SELECT setval(pg_get_serial_sequence('locations', 'id'), max(id)) FROM locations;

COPY location_subscriptions
FROM 'data/location_subscriptions.csv'
DELIMITER ','
CSV HEADER;
SELECT setval(pg_get_serial_sequence('location_subscriptions', 'id'), max(id)) FROM location_subscriptions;

COPY events(ID, title, description, status_id, user_id, location_id, organizer_id, latitude, longitude, start_datetime, end_datetime, image_path)
FROM 'data/events.csv'
DELIMITER ','
CSV HEADER;
SELECT setval(pg_get_serial_sequence('events', 'id'), max(id)) FROM events;

-- UPDATE events
-- SET location = ST_SetSRID(ST_MakePoint(longitude, latitude), 4326)::geography;

-- ALTER TABLE IF EXISTS events
-- ALTER COLUMN location SET NOT NULL;

CREATE INDEX idx_events_location ON events USING GIST(location);

-- COPY event_subscriptions
-- FROM 'data/event_subscriptions.csv'
-- DELIMITER ','
-- CSV HEADER;
-- SELECT setval(pg_get_serial_sequence('event_subscriptions', 'id'), max(id)) FROM event_subscriptions;

COPY categories
FROM 'data/categories.csv'
DELIMITER ','
CSV HEADER;
SELECT setval(pg_get_serial_sequence('categories', 'id'), max(id)) FROM categories;

COPY category_subscriptions
FROM 'data/category_subscriptions.csv'
DELIMITER ','
CSV HEADER;
SELECT setval(pg_get_serial_sequence('category_subscriptions', 'id'), max(id)) FROM category_subscriptions;

COPY event_categories
FROM 'data/event_categories.csv'
DELIMITER ','
CSV HEADER;
SELECT setval(pg_get_serial_sequence('event_categories', 'id'), max(id)) FROM event_categories;

COPY ad_agent_requests
FROM 'data/ad_agent_requests.csv'
DELIMITER ','
CSV HEADER;
SELECT setval(pg_get_serial_sequence('ad_agent_requests', 'id'), max(id)) FROM ad_agent_requests;
