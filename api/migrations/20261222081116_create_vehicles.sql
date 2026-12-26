CREATE TYPE vehicle_type AS ENUM('bus', 'tram');

create TABLE vehicles (
id BIGINT GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
fleet_number TEXT NOT NULL UNIQUE,
registration_number TEXT UNIQUE,
model TEXT NOT NULL,
vehicle_type vehicle_type NOT NULL DEFAULT 'bus',
created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
)