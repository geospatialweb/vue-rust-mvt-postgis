import { Layer, LayerType } from '@/constants'

const mvtBaseUrl = import.meta.env.VITE_MVT_BASE_URL

export default [
  {
    id: Layer.Biosphere,
    type: LayerType.Fill,
    source: {
      type: LayerType.Vector,
      url: `${mvtBaseUrl}/${Layer.Biosphere}`
    },
    'source-layer': Layer.Biosphere,
    layout: {
      visibility: 'none'
    },
    paint: {
      'fill-color': '#0A0',
      'fill-opacity': 0.4,
      'fill-outline-color': '#000'
    }
  },
  {
    id: Layer.BiosphereBorder,
    type: LayerType.Line,
    source: {
      type: LayerType.Vector,
      url: `${mvtBaseUrl}/${Layer.Biosphere}`
    },
    'source-layer': Layer.Biosphere,
    layout: {
      visibility: 'none'
    },
    paint: {
      'line-color': '#000',
      'line-width': 1.5
    }
  },
  {
    id: Layer.Trails,
    type: LayerType.Line,
    source: {
      type: LayerType.Vector,
      url: `${mvtBaseUrl}/${Layer.Trails}`
    },
    'source-layer': Layer.Trails,
    layout: {
      visibility: 'none'
    },
    paint: {
      'line-color': '#900',
      'line-width': 3
    }
  }
]
