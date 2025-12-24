import { Container, Service } from 'typedi'

import { Route } from '@/constants'
import { CredentialsService, RouterService } from '@/services'

import type { ICredentialsState, IUser } from '@/interfaces'

@Service()
export default class RegistrationService {
  register = async (credentials: ICredentialsState): Promise<void> => {
    let user = await this.#verifyUsername(credentials)
    if (user) {
      return this.#setCredentialsState({ ...credentials, isCorrect: true, isValid: false })
    }
    user = await this.#registerUser(credentials)
    if (!user) {
      return this.#setCredentialsState({ ...credentials, isCorrect: false, isValid: true })
    }
    this.#setCredentialsState({ ...credentials, isCorrect: true, isValid: true })
    await this.#setRoute(Route.Login)
  }

  async #verifyUsername(credentials: ICredentialsState): Promise<IUser> {
    const { verifyUsername } = Container.get(CredentialsService)
    return verifyUsername(credentials)
  }

  async #registerUser(credentials: ICredentialsState): Promise<IUser> {
    const { registerUser } = Container.get(CredentialsService)
    return registerUser(credentials)
  }

  async #setRoute(route: string): Promise<void> {
    const { setRoute } = Container.get(RouterService)
    await setRoute(route)
  }

  #setCredentialsState(state: ICredentialsState): void {
    const credentialsService = Container.get(CredentialsService)
    credentialsService.credentialsState = state
  }
}
