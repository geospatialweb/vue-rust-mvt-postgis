import { Layer, LayerType } from '@/enums'

export default [
  {
    id: Layer.Biosphere,
    type: LayerType.Fill,
    source: Layer.Biosphere,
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
    source: Layer.BiosphereBorder,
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
    source: Layer.Trails,
    layout: {
      visibility: 'none'
    },
    paint: {
      'line-color': '#900',
      'line-width': 3
    }
  }
]
