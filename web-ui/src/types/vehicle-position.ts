export interface VehiclePosition {
    external_id: string;
    fleet_number: string | null;
    vehicle_type: "bus" | "tram" | null;
    license_plate: string | null;
    route_id: string | null;
    latitude: number;
    longitude: number;
    bearing: number | null;
    speed: number | null;
    timestamp: number | null;
}