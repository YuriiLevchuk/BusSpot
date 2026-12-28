import { MapContainer, TileLayer } from "react-leaflet";
import "leaflet/dist/leaflet.css";
import VehicleMarkers from "./VehicleMarker.tsx";

const CARTO_API_KEY = import.meta.env.VITE_CARTO_API_KEY;

const MapView = () => {
    return (
        <MapContainer
            center={[50.79646, 19.12409]}
            zoom={13}
            minZoom={11}
            maxZoom={19}
            style={{ height: "100%", width: "100%" }}
        >
            <TileLayer
                url={`https://{s}.basemaps.cartocdn.com/dark_all/{z}/{x}/{y}{r}.png?key=${CARTO_API_KEY}`}
                attribution='&copy; <a href="https://www.openstreetmap.org/copyright">OpenStreetMap contributors</a> &copy; <a href="https://carto.com/attributions">CARTO</a>'
                subdomains="abcd"
                maxZoom={20}
                keepBuffer={6}
                updateWhenIdle={false}
                updateWhenZooming={true}
                updateInterval={100}
            />

            <VehicleMarkers/>
        </MapContainer>
    );
};

export default MapView;