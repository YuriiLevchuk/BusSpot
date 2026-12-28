import type { VehiclePosition } from "../types/vehicle-position";

export async function fetchVehiclePositions(): Promise<VehiclePosition[]> {
    const response = await fetch("/api/positions");

    if (!response.ok) {
        throw new Error("Failed to fetch vehicle positions");
    }
    const vehicles: VehiclePosition[] = await response.json();
    console.log(vehicles);
    return vehicles;
}