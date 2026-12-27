CREATE TABLE vehicle_positions (
vehicle_id BIGINT NOT NULL REFERENCES vehicles(id),
latitude DOUBLE PRECISION NOT NULL
    CHECK (latitude BETWEEN -90 AND 90),
longitude DOUBLE PRECISION NOT NULL
    CHECK (longitude BETWEEN -180 AND 180),
bearing REAL
    CHECK (bearing >= 0 AND bearing < 360),
speed REAL
    CHECK (speed >= 0),
recorded_at TIMESTAMPTZ NOT NULL,
created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

PRIMARY KEY (vehicle_id, recorded_at)
);