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
import { State, Store } from '@/constants'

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
  #app = <IAppState>{ ...app }
  #auth = <IAuthState>{ ...auth }
  #credentials = <ICredentialsState>{ ...credentials }
  #deckglSettings = <IDeckglSettingsState>{ ...deckgl.settings }
  #hexagonLayer = <IHexagonLayerState>{ ...hexagonLayer.state }
  #hexagonLayerControllerSliderLabels = <IHexagonLayerControllerSliderLabelsState>{
    ...hexagonLayerControllerSliderLabels
  }
  #layerController = <ILayerControllerState[]>[...layerControllerLayers]
  #layerVisibility = <ILayerVisibilityState>{ ...layerVisibility }
  #mapboxSettings = <IMapboxSettingsState>{ ...mapbox.settings }
  #mapboxStyles = <IMapboxStyleState>{ ...mapbox.styles }
  #markerVisibility = <IMarkerVisibilityState>{ ...markerVisibility }
  #modal = <IModalState>{ ...modal }
  #useStore: UseStoreDefinition = defineStore(Store.State, {})

  constructor() {
    this.#defineUseStore()
  }

  getState = (id: string): StoreState => {
    return this.#useStore().getState(id)
  }

  setState = (id: string, state: StoreState): void => {
    this.#useStore().setState(id, state)
  }

  #defineUseStore(): void {
    this.#useStore = defineStore(Store.State, {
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
