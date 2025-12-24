import { defineStore } from 'pinia'
import { Service } from 'typedi'

import {
  app,
  auth,
  credentials,
  deckgl,
  hexagonLayer,
  hexagonLayerControllerSliderLabels,
  layerControllerLayers,
  layerVisibility,
  mapbox,
  markerVisibility,
  modal
} from '@/configuration'
import { State } from '@/constants'

import type {
  IAppState,
  IAuthState,
  ICredentialsState,
  IDeckglSettingsState,
  IHexagonLayerState,
  IHexagonLayerControllerSliderLabelsState,
  ILayerControllerState,
  ILayerVisibilityState,
  IMapboxSettingsState,
  IMapboxStyleState,
  IMarkerVisibilityState,
  IModalState,
  IStoreState
} from '@/interfaces'
import type { StoreState, UseStoreDefinition } from '@/types'

@Service()
export default class StoreService {
  #app: IAppState
  #auth: IAuthState
  #credentials: ICredentialsState
  #deckglSettings: IDeckglSettingsState
  #hexagonLayer: IHexagonLayerState
  #hexagonLayerControllerSliderLabels: IHexagonLayerControllerSliderLabelsState
  #layerController: ILayerControllerState[]
  #layerVisibility: ILayerVisibilityState
  #mapboxSettings: IMapboxSettingsState
  #mapboxStyles: IMapboxStyleState
  #markerVisibility: IMarkerVisibilityState
  #modal: IModalState
  #useStore: UseStoreDefinition

  constructor() {
    this.#app = { ...app }
    this.#auth = { ...auth }
    this.#credentials = { ...credentials }
    this.#deckglSettings = { ...deckgl.settings }
    this.#hexagonLayer = { ...hexagonLayer.state }
    this.#hexagonLayerControllerSliderLabels = { ...hexagonLayerControllerSliderLabels }
    this.#layerController = [...layerControllerLayers]
    this.#layerVisibility = { ...layerVisibility }
    this.#mapboxSettings = { ...mapbox.settings }
    this.#mapboxStyles = { ...mapbox.styles }
    this.#markerVisibility = { ...markerVisibility }
    this.#modal = { ...modal }
    this.#useStore = defineStore('state', {})
    this.#defineUseStore()
  }

  getState = (id: string): StoreState => {
    return this.#useStore().getState(id)
  }

  setState = (id: string, state: StoreState): void => {
    this.#useStore().setState(id, state)
  }

  #defineUseStore(): void {
    this.#useStore = defineStore('state', {
      state: (): IStoreState => ({
        [State.App]: this.#app,
        [State.Auth]: this.#auth,
        [State.Credentials]: this.#credentials,
        [State.DeckglSettings]: this.#deckglSettings,
        [State.HexagonLayer]: this.#hexagonLayer,
        [State.HexagonLayerControllerSliderLabels]: this.#hexagonLayerControllerSliderLabels,
        [State.LayerController]: this.#layerController,
        [State.LayerVisibility]: this.#layerVisibility,
        [State.MapboxSettings]: this.#mapboxSettings,
        [State.MapboxStyle]: this.#mapboxStyles,
        [State.MarkerVisibility]: this.#markerVisibility,
        [State.Modal]: this.#modal
      }),
      actions: {
        setState(id: string, state: StoreState): void {
          this.$patch({ [id]: state })
        }
      },
      getters: {
        getState: (state: IStoreState): ((id: string) => StoreState) => {
          return (id: string): StoreState => state[id as keyof IStoreState]
        }
      }
    })
  }
}
