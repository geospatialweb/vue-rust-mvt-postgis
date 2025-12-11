import { Layer, LayerType, MapboxStyle } from '@/constants'

export default {
  navigationControl: {
    position: 'top-right',
    visualizePitch: true
  },
  options: {
    container: 'mapbox',
    doubleClickZoom: false
  },
  settings: {
    bearing: 0,
    center: { lng: -76.25, lat: 44.5 },
    maxPitch: 75,
    maxZoom: 18,
    minZoom: 2,
    pitch: 0,
    style: import.meta.env.VITE_MAPBOX_STYLE_OUTDOORS_URL,
    zoom: 7
  },
  skyLayer: {
    id: Layer.Sky,
    type: LayerType.Sky,
    paint: {
      'sky-type': 'atmosphere',
      'sky-atmosphere-sun': [0.0, 0.0],
      'sky-atmosphere-sun-intensity': 25
    }
  },
  styles: {
    outdoors: {
      id: MapboxStyle.Outdoors,
      isActive: true,
      url: import.meta.env.VITE_MAPBOX_STYLE_OUTDOORS_URL
    },
    satellite: {
      id: MapboxStyle.Satellite,
      isActive: false,
      url: import.meta.env.VITE_MAPBOX_STYLE_SATELLITE_URL
    }
  }
}
