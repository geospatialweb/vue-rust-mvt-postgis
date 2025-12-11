import { Container, Service } from 'typedi'

import { State } from '@/constants'
import { EnvService, HttpService, StoreService } from '@/services'

import type { IAuthState, ICredentialsState, IUser } from '@/interfaces'
import type { HttpRequest } from '@/types'

@Service()
export default class CredentialsService {
  #endpointPathPrefix: string
  #httpService: HttpService

  constructor() {
    const { env } = Container.get(EnvService)
    this.#endpointPathPrefix = env.credentialsPathPrefix
    this.#httpService = Container.get(HttpService)
  }

  get credentialsState(): ICredentialsState {
    const { getState } = Container.get(StoreService)
    return <ICredentialsState>getState(State.Credentials)
  }

  set credentialsState(state: ICredentialsState) {
    const { setState } = Container.get(StoreService)
    setState(State.Credentials, state)
  }

  getAuthState = async ({ username, role }: ICredentialsState): Promise<IAuthState> => {
    const { env } = Container.get(EnvService),
      query = <HttpRequest>{ params: { username, role } },
      endpoint = `${this.#endpointPathPrefix}${env.getAuthEndpoint}`
    return <IAuthState>await this.#httpService.get(endpoint, query)
  }

  login = async ({ username, password, role }: ICredentialsState): Promise<boolean> => {
    const { env } = Container.get(EnvService),
      query = <HttpRequest>{ params: { username, password, role } },
      endpoint = `${this.#endpointPathPrefix}${env.loginEndpoint}`
    return <boolean>await this.#httpService.get(endpoint, query)
  }

  register = async ({ username, password, role }: ICredentialsState): Promise<IUser> => {
    const { env } = Container.get(EnvService),
      body = <HttpRequest>{ username, password, role },
      endpoint = `${this.#endpointPathPrefix}${env.registerEndpoint}`
    return <IUser>await this.#httpService.post(endpoint, body)
  }

  validateUser = async ({ username, role }: ICredentialsState): Promise<IUser> => {
    const { env } = Container.get(EnvService),
      query = <HttpRequest>{ params: { username, role } },
      endpoint = `${this.#endpointPathPrefix}${env.validateUserEndpoint}`
    return <IUser>await this.#httpService.get(endpoint, query)
  }
}
