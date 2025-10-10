import { Container, Service } from 'typedi'

import { Endpoint, EndpointPrefix } from '@/enums'
import { HttpService } from '@/services'

import type { ICredentialsState, IUser } from '@/interfaces'
import type { HttpRequest } from '@/types'

@Service()
export default class AdminService {
  #endpointPrefix: EndpointPrefix
  #httpService: HttpService

  constructor() {
    this.#endpointPrefix = EndpointPrefix.Admin
    this.#httpService = Container.get(HttpService)
  }

  deleteUser = async ({ username, role }: ICredentialsState, jwtToken: string): Promise<IUser> => {
    const query = <HttpRequest>{ params: { username, role } },
      endpoint = `${this.#endpointPrefix}${Endpoint.DeleteUser}`
    return <IUser>await this.#httpService.delete(endpoint, query, jwtToken)
  }

  getUser = async ({ username, role }: ICredentialsState, jwtToken: string): Promise<IUser> => {
    const query = <HttpRequest>{ params: { username, role } },
      endpoint = `${this.#endpointPrefix}${Endpoint.GetUser}`
    return <IUser>await this.#httpService.get(endpoint, query, jwtToken)
  }

  updatePassword = async ({ username, password, role }: ICredentialsState, jwtToken: string): Promise<IUser> => {
    const body = <HttpRequest>{ username, password, role },
      endpoint = `${this.#endpointPrefix}${Endpoint.UpdatePassword}`
    return <IUser>await this.#httpService.patch(endpoint, body, jwtToken)
  }
}
