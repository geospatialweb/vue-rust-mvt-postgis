import { Container, Service } from 'typedi'

import { Route } from '@/enums'
import { AuthorizationService, CredentialsService, MarkerService, RouterService } from '@/services'

import type { IAuthState, ICredentialsState, IUser } from '@/interfaces'

@Service()
export default class AuthenticationService {
  login = async (credentials: ICredentialsState): Promise<void> => {
    const user = await this.#validateUser(credentials)
    if (!user) {
      return this.#setCredentialsState({ ...credentials, isCorrect: true, isValid: false })
    }
    const login = await this.#login(credentials)
    if (!login) {
      return this.#setCredentialsState({ ...credentials, isCorrect: false, isValid: true })
    }
    this.#setCredentialsState({ ...credentials, isCorrect: true, isValid: true })
    const authState = await this.#getAuthState(credentials)
    if (!authState) {
      return alert('500 (Internal Server Error)')
    }
    this.#setAuthState(authState)
    await this.#setMarkerFeatures(authState)
    await this.#setRoute(Route.Mapbox)
  }

  async #validateUser(credentials: ICredentialsState): Promise<IUser> {
    const { validateUser } = Container.get(CredentialsService)
    return validateUser(credentials)
  }

  async #login(credentials: ICredentialsState): Promise<boolean> {
    const { login } = Container.get(CredentialsService)
    return login(credentials)
  }

  async #getAuthState(credentials: ICredentialsState): Promise<IAuthState> {
    const { getAuthState } = Container.get(CredentialsService),
      authState = await getAuthState(credentials)
    return authState
  }

  async #setMarkerFeatures({ jwtToken }: IAuthState): Promise<void> {
    const { setMarkerFeatures } = Container.get(MarkerService)
    await setMarkerFeatures(jwtToken)
  }

  async #setRoute(route: string): Promise<void> {
    const { setRoute } = Container.get(RouterService)
    await setRoute(route)
  }

  #setCredentialsState(state: ICredentialsState): void {
    const credentialsService = Container.get(CredentialsService)
    credentialsService.credentialsState = state
  }

  #setAuthState(state: IAuthState): void {
    const authorizationService = Container.get(AuthorizationService)
    authorizationService.authState = state
  }
}
