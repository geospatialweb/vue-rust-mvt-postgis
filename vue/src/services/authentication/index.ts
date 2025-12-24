import { Container, Service } from 'typedi'

import { Route } from '@/constants'
import { AuthorizationService, CredentialsService, MarkerService, RouterService } from '@/services'

import type { IAuthState, ICredentialsState, IUser } from '@/interfaces'

@Service()
export default class AuthenticationService {
  login = async (credentials: ICredentialsState): Promise<void> => {
    const user = await this.#verifyUsername(credentials)
    if (!user) {
      return this.#setCredentialsState({ ...credentials, isCorrect: true, isValid: false })
    }
    const isVerified = await this.#verifyPassword(credentials)
    if (!isVerified) {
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

  async #verifyUsername(credentials: ICredentialsState): Promise<IUser> {
    const { verifyUsername } = Container.get(CredentialsService)
    return verifyUsername(credentials)
  }

  async #verifyPassword(credentials: ICredentialsState): Promise<boolean> {
    const { verifyPassword } = Container.get(CredentialsService)
    return verifyPassword(credentials)
  }

  async #getAuthState(credentials: ICredentialsState): Promise<IAuthState> {
    const { getAuthState } = Container.get(CredentialsService),
      authState = await getAuthState(credentials)
    return authState
  }

  async #setMarkerFeatures({ token }: IAuthState): Promise<void> {
    const { setMarkerFeatures } = Container.get(MarkerService)
    await setMarkerFeatures(token)
  }

  async #setRoute(route: string): Promise<void> {
    const { setRoute } = Container.get(RouterService)
    await setRoute(route)
  }

  #setAuthState(state: IAuthState): void {
    const authorizationService = Container.get(AuthorizationService)
    authorizationService.authState = state
  }

  #setCredentialsState(state: ICredentialsState): void {
    const credentialsService = Container.get(CredentialsService)
    credentialsService.credentialsState = state
  }
}
