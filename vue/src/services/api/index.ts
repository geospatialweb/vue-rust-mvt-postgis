import { Container, Service } from 'typedi'

import { Endpoint, EndpointPrefix } from '@/enums'
import { HttpService } from '@/services'

import type { FeatureCollection } from 'geojson'
import type { ICredentialsState, IGeoJsonParam, IMapboxAccessToken } from '@/interfaces'
import type { HttpRequest } from '@/types'

@Service()
export default class ApiService {
  #endpointPrefix: EndpointPrefix
  #httpService: HttpService

  constructor() {
    this.#endpointPrefix = EndpointPrefix.Api
    this.#httpService = Container.get(HttpService)
  }

  getGeoJsonFeatureCollection = async (
    { columns, table }: IGeoJsonParam,
    { role }: ICredentialsState,
    jwtToken: string
  ): Promise<FeatureCollection> => {
    const query = <HttpRequest>{ params: { columns, table, role } },
      endpoint = `${this.#endpointPrefix}${Endpoint.GetGeoJson}`
    return <FeatureCollection>await this.#httpService.get(endpoint, query, jwtToken)
  }

  getMapboxAccessToken = async ({ role }: ICredentialsState, jwtToken: string): Promise<IMapboxAccessToken> => {
    const query = <HttpRequest>{ params: { role } },
      endpoint = `${this.#endpointPrefix}${Endpoint.GetMapboxAccessToken}`
    return <IMapboxAccessToken>await this.#httpService.get(endpoint, query, jwtToken)
  }
}
