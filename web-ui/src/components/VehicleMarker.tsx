import { useEffect, useState } from "react";
import {CircleMarker, useMap, useMapEvents} from "react-leaflet";

import { fetchVehiclePositions } from "../api/vehicles-positions";
import type { VehiclePosition } from "../types/vehicle-position";

const VehicleMarkers = () => {
    const map = useMap();
    const [zoom, setZoom] = useState(map.getZoom());
    const [vehicles, setVehicles] = useState<VehiclePosition[]>([]);
    const markerRadius = Math.min(12, Math.max(4, zoom - 7));

    useMapEvents({
        zoomend: () => setZoom(map.getZoom()),
    });


    useEffect(() => {
        const updatePositions = async () => {
            try {
                const positions = await fetchVehiclePositions();
                setVehicles(positions);
            } catch (error) {
                console.error(error);
            }
        };

        updatePositions();

        const interval = setInterval(updatePositions, 5000);

        return () => clearInterval(interval);
    }, []);

    return (
        <>
            {vehicles.map((vehicle) => (
                    <CircleMarker
                        key={vehicle.external_id}
                        center={[vehicle.latitude, vehicle.longitude]}
                        radius={markerRadius}
                        pathOptions={{
                            color: "white",
                            weight: 1,
                            fillColor:
                            vehicle.vehicle_type === "tram"
                                ? "#d94c3b"
                                : "#6584c8",
                            fillOpacity: 1,
                        }}
        >
    </CircleMarker>
))}
    </>
);
};

export default VehicleMarkers;