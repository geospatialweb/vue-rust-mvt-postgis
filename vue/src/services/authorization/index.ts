import mapboxgl from 'mapbox-gl'
import { Container, Service } from 'typedi'

import { State } from '@/constants'
import { EnvService, StoreService } from '@/services'

import type { IAuthState } from '@/interfaces'
import type { MapboxAccessToken } from '@/types'

@Service()
export default class AuthorizationService {
  get authState(): IAuthState {
    const { getState } = Container.get(StoreService)
    return <IAuthState>getState(State.Auth)
  }

  set authState(state: IAuthState) {
    const { setState } = Container.get(StoreService)
    setState(State.Auth, state)
  }

  get mapboxAccessToken(): MapboxAccessToken {
    return mapboxgl.accessToken
  }

  set #mapboxAccessToken(token: string) {
    mapboxgl.accessToken = token
  }

  setMapboxAccessToken = async (): Promise<void> => {
    const { env } = Container.get(EnvService)
    this.#mapboxAccessToken = env.mapboxAccessToken
  }
}
