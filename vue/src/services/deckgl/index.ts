import { Deck, Viewport } from '@deck.gl/core'
import { Map } from 'mapbox-gl'
import { Container, Service } from 'typedi'

import { deckgl } from '@/configuration'
import { Event, State } from '@/constants'
import { AuthorizationService, HexagonLayerService, ModalService, StoreService } from '@/services'

import type { LngLatLike } from 'mapbox-gl'
import type { IDeckglOption, IDeckglSettingsState } from '@/interfaces'

@Service()
export default class DeckglService {
  #deck: typeof Deck
  #deckglOptions: IDeckglOption

  /* prettier-ignore */
  constructor(private _deck: typeof Deck, private _map: Map) {
    this.#deckglOptions = deckgl.options
  }

  get deck(): typeof Deck {
    return this.#deck
  }

  get map(): Map {
    return this._map
  }

  get #deckglSettingsState(): IDeckglSettingsState {
    const { getState } = Container.get(StoreService)
    return <IDeckglSettingsState>getState(State.DeckglSettings)
  }

  set #deckglSettingsState(state: IDeckglSettingsState) {
    const { setState } = Container.get(StoreService)
    setState(State.DeckglSettings, state)
  }

  loadHexagonLayer = async (): Promise<void> => {
    this.#showModal()
    this.#loadDeck()
    await this.#loadMap()
  }

  removeMapResources = (): void => {
    this._map && this._map.remove()
  }

  setInitialDeckglZoomState = (zoom: number): void => {
    const state = <IDeckglSettingsState>{ ...this.#deckglSettingsState, zoom }
    this.#setDeckglSettingsState(state)
  }

  #loadDeck(): void {
    const { id, canvas, controller } = this.#deckglOptions,
      initialViewState = this.#deckglSettingsState
    this.#deck = new Deck({
      id,
      canvas,
      controller,
      initialViewState,
      onViewStateChange: ({ viewState }: typeof Viewport): void => {
        /* prettier-ignore */
        const
          { bearing, latitude, longitude, maxPitch, maxZoom, minZoom, pitch, zoom }: IDeckglSettingsState = viewState,
          center = <LngLatLike>[longitude, latitude],
          settings = <IDeckglSettingsState>{
            bearing,
            center,
            latitude,
            longitude,
            maxPitch,
            maxZoom,
            minZoom,
            pitch,
            zoom
          }
        this.#setDeckglSettingsState(settings)
        this.#mapJumpTo()
      },
      getTooltip: ({ object }: Record<string, Record<string, number[]>>): string | null => {
        if (!object) return null
        const { count }: Record<string, number[]> = object
        if (count) return `${count} Accidents`
        return null
      }
    })
  }

  #mapJumpTo(): void {
    this._map.jumpTo(this.#deckglSettingsState)
  }

  #setDeckglSettingsState(state: IDeckglSettingsState): void {
    this.#deckglSettingsState = state
  }

  async #loadMap(): Promise<void> {
    const { container, interactive, style } = this.#deckglOptions,
      { mapboxAccessToken, setMapboxAccessToken } = Container.get(AuthorizationService)
    if (!mapboxAccessToken) await setMapboxAccessToken()
    this._map = new Map({ container, interactive, style, ...this.#deckglSettingsState })
      /* prettier-ignore */
      .on(Event.Load, async (): Promise<void> => {
        await this.#renderHexagonLayer()
        this.#hideModal()
      })
  }

  async #renderHexagonLayer(): Promise<void> {
    const { renderHexagonLayer } = Container.get(HexagonLayerService)
    await renderHexagonLayer()
  }

  #hideModal(): void {
    const { hideModal } = Container.get(ModalService)
    hideModal()
  }

  #showModal(): void {
    const { showModal } = Container.get(ModalService)
    showModal()
  }
}
