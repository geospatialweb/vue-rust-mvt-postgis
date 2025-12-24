import { Container, Service } from 'typedi'

import { mediaQueryCollection } from '@/configuration'
import { State } from '@/constants'
import { DeckglService, LogService, MapboxService, StoreService, TrailService } from '@/services'

import type { IAppState } from '@/interfaces'
import type { MediaQuery, MediaQueryCollection } from '@/types'

@Service()
export default class AppService {
  #mediaQueryCollection: MediaQueryCollection
  #state: IAppState

  constructor() {
    this.#mediaQueryCollection = mediaQueryCollection
    this.#state = { ...this.appState }
  }

  get appState(): IAppState {
    const { getState } = Container.get(StoreService)
    return <IAppState>getState(State.App)
  }

  set #appState(state: IAppState) {
    const { setState } = Container.get(StoreService)
    setState(State.App, state)
  }

  setAppState = (): void => {
    this.#state.initialZoom = this.#getInitialZoom()
    this.#state.isMobile = this.#isMobile()
    this.#appState = this.#state
  }

  setInitialZoom = (): void => {
    const { initialZoom } = this.appState
    if (!initialZoom) {
      const { logErrorMessage } = Container.get(LogService)
      return logErrorMessage('initial zoom setting is missing')
    }
    const { deckgl, mapbox, trail } = initialZoom,
      { setInitialDeckglZoomState } = Container.get(DeckglService),
      { setInitialMapboxZoomState } = Container.get(MapboxService),
      { setInitialTrailZoomState } = Container.get(TrailService)
    setInitialDeckglZoomState(deckgl)
    setInitialMapboxZoomState(mapbox)
    setInitialTrailZoomState(trail)
  }

  #getInitialZoom(): MediaQuery {
    const isMatch = ([mediaQuery]: [string, MediaQuery]): boolean => window.matchMedia(mediaQuery).matches,
      mediaQuery = Object.entries(this.#mediaQueryCollection).find(isMatch)
    return mediaQuery && mediaQuery[1]
  }

  #isMobile(): boolean {
    const mobile = /Android|BB|iPad|iPhone|Nokia/i
    return !!mobile.exec(navigator.userAgent)
  }
}
