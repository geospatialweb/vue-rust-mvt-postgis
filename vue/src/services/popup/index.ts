import { Popup } from 'mapbox-gl'
import { Container, Service } from 'typedi'

import { LogService, MapboxService } from '@/services'

import type { Feature, GeoJsonProperties, Point } from 'geojson'
import type { LngLat, LngLatLike } from 'mapbox-gl'
import type { IGeoJsonProperty } from '@/interfaces'

@Service()
export default class PopupService {
  #popup: Popup

  constructor() {
    this.#popup = new Popup({ closeButton: false })
  }

  addLayerPopup = (lngLat: LngLatLike, properties: GeoJsonProperties): void => {
    this.#setLayerPopupLngLat(lngLat)
    this.#setPopupHTML(<IGeoJsonProperty>properties)
    this.#setPopupOffset(4)
    this.#addPopupToMap()
  }

  addMarkerPopup = ({ geometry, properties }: Feature): void => {
    this.#setMarkerPopupLngLat(<Feature>{ geometry, properties })
    this.#setPopupHTML(<IGeoJsonProperty>properties)
    this.#setPopupOffset(14)
    this.#addPopupToMap()
  }

  removePopup = (): void => {
    this.#popup && this.#popup.remove()
  }

  #addPopupToMap(): void {
    const { map } = Container.get(MapboxService)
    this.#popup.addTo(map)
  }

  #setLayerPopupLngLat(lngLat: LngLatLike): void {
    this.#popup.setLngLat(lngLat)
  }

  #setMarkerPopupLngLat({ geometry, properties }: Feature): void {
    const { lng, lat } = <LngLat>properties
    /* prettier-ignore */
    lng && lat
      ? this.#popup.setLngLat([lng, lat])
      : this.#popup.setLngLat(<LngLatLike>(<Point>geometry).coordinates)
  }

  #setPopupHTML({ description, name }: IGeoJsonProperty): void {
    if (!description || !name) {
      const { logErrorMessage } = Container.get(LogService)
      return logErrorMessage('description or name property is missing')
    }
    this.#popup.setHTML(
      `<div class="bold">${name}</div>
       <div>${description}</div>`
    )
  }

  #setPopupOffset(offset: number): void {
    this.#popup.setOffset(offset)
  }
}
