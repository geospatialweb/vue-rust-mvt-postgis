import { Layer } from '@/constants'

export default {
  options: {
    canvas: Layer.Hexagon,
    container: 'deckgl',
    controller: true,
    id: Layer.Hexagon,
    interactive: false,
    style: import.meta.env.VITE_MAPBOX_STYLE_DARK_URL
  },
  settings: {
    bearing: -30,
    center: { lng: -3.0, lat: 53.0 },
    latitude: 53.0,
    longitude: -3.0,
    maxPitch: 75,
    maxZoom: 12,
    minZoom: 4,
    pitch: 50,
    zoom: 4.5
  }
}
