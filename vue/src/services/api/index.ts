import { Container, Service } from 'typedi'

import { EnvService, HttpService } from '@/services'

import type { FeatureCollection } from 'geojson'
import type { ICredentialsState, IGeoJsonParam } from '@/interfaces'
import type { HttpRequest } from '@/types'

@Service()
export default class ApiService {
  #endpointPathPrefix: string
  #httpService: HttpService

  constructor() {
    const { env } = Container.get(EnvService)
    this.#endpointPathPrefix = env.apiPathPrefix
    this.#httpService = Container.get(HttpService)
  }

  getGeoJsonFeatureCollection = async (
    { columns, table }: IGeoJsonParam,
    { role }: ICredentialsState,
    token: string
  ): Promise<FeatureCollection> => {
    const { env } = Container.get(EnvService),
      query = <HttpRequest>{ params: { columns, table, role } },
      endpoint = `${this.#endpointPathPrefix}${env.getGeojsonFeatureCollectionEndpoint}`
    return <FeatureCollection>await this.#httpService.get(endpoint, query, token)
  }
}
