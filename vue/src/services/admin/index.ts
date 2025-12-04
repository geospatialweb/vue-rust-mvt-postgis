import { Container, Service } from 'typedi'

import { EnvService, HttpService } from '@/services'

import type { ICredentialsState, IUser } from '@/interfaces'
import type { HttpRequest } from '@/types'

@Service()
export default class AdminService {
  #endpointPathPrefix: string
  #httpService: HttpService

  constructor() {
    const { env } = Container.get(EnvService)
    this.#endpointPathPrefix = env.adminPathPrefix
    this.#httpService = Container.get(HttpService)
  }

  deleteUser = async ({ username, role }: ICredentialsState, token: string): Promise<IUser> => {
    const { env } = Container.get(EnvService),
      query = <HttpRequest>{ params: { username, role } },
      endpoint = `${this.#endpointPathPrefix}${env.deleteUserEndpoint}`
    return <IUser>await this.#httpService.delete(endpoint, query, token)
  }

  getUser = async ({ username, role }: ICredentialsState, token: string): Promise<IUser> => {
    const { env } = Container.get(EnvService),
      query = <HttpRequest>{ params: { username, role } },
      endpoint = `${this.#endpointPathPrefix}${env.getUserEndpoint}`
    return <IUser>await this.#httpService.get(endpoint, query, token)
  }

  updatePassword = async ({ username, password, role }: ICredentialsState, token: string): Promise<IUser> => {
    const { env } = Container.get(EnvService),
      body = <HttpRequest>{ username, password, role },
      endpoint = `${this.#endpointPathPrefix}${env.updatePasswordEndpoint}`
    return <IUser>await this.#httpService.patch(endpoint, body, token)
  }
}
