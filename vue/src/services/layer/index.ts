import { FeatureCollection } from 'geojson'
import { Container, Service } from 'typedi'

import { layers, layerParams } from '@/configuration'
import { ApiService, CredentialsService, LogService } from '@/services'

import type { LayerSpecification } from 'mapbox-gl'
import type { IGeoJsonParam } from '@/interfaces'
import type { LayersHashmap } from '@/types'

@Service()
export default class LayerService {
  #layerFeatureCollections = <FeatureCollection[]>[]
  #layerParams = <IGeoJsonParam[]>layerParams
  #layers = <LayerSpecification[]>layers
  #layersHashmap: LayersHashmap = new Map()

  get layerFeatureCollections(): FeatureCollection[] {
    return this.#layerFeatureCollections
  }

  get layers(): LayerSpecification[] {
    return this.#layers
  }

  get layersHashmap(): LayersHashmap {
    return this.#layersHashmap
  }

  setLayerFeatureCollections = async (jwtToken: string): Promise<void> => {
    for (const [idx, { id }] of this.layers.entries()) {
      const fc = await this.#getLayerFeatureCollection(this.#layerParams[idx], jwtToken)
      if (!fc?.features?.length) {
        const { logErrorMessage } = Container.get(LogService)
        return logErrorMessage(`no ${this.setLayerFeatureCollections.name.slice(3)} found`)
      }
      this.#setLayerFeatureCollections(fc)
      this.#setLayersHashmap(id, idx)
    }
  }

  async #getLayerFeatureCollection(layerParams: IGeoJsonParam, jwtToken: string): Promise<FeatureCollection> {
    const { credentialsState: credentials } = Container.get(CredentialsService),
      { getGeoJsonFeatureCollection } = Container.get(ApiService)
    return getGeoJsonFeatureCollection(layerParams, credentials, jwtToken)
  }

  #setLayerFeatureCollections(fc: FeatureCollection): void {
    this.#layerFeatureCollections = [...this.#layerFeatureCollections, fc]
  }

  #setLayersHashmap(id: string, idx: number): void {
    this.#layersHashmap.set(id, idx)
  }
}
