import { Container, Service } from 'typedi'

import { EnvService, HttpService } from '@/services'

import type { FeatureCollection } from 'geojson'
import type { ICredentialsState, IGeoJsonParam, IMapboxAccessToken } from '@/interfaces'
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
    jwtToken: string
  ): Promise<FeatureCollection> => {
    const { env } = Container.get(EnvService),
      query = <HttpRequest>{ params: { columns, table, role } },
      endpoint = `${this.#endpointPathPrefix}${env.getGeoJsonEndpoint}`
    return <FeatureCollection>await this.#httpService.get(endpoint, query, jwtToken)
  }

  getMapboxAccessToken = async ({ role }: ICredentialsState, jwtToken: string): Promise<IMapboxAccessToken> => {
    const { env } = Container.get(EnvService),
      query = <HttpRequest>{ params: { role } },
      endpoint = `${this.#endpointPathPrefix}${env.getMapboxAccessTokenEndpoint}`
    return <IMapboxAccessToken>await this.#httpService.get(endpoint, query, jwtToken)
  }
}
