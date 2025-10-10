import { Container } from 'typedi'

import { ApiService } from '@/services'
import { testData } from '@/test'

import type { ICredentialsState, IGeoJsonParam } from '@/interfaces'

const { credentials } = testData as { credentials: ICredentialsState },
  apiService = Container.get(ApiService)

describe('ApiService test suite 1', (): void => {
  test('getGeoJsonFeatureCollection method should be called with a return', async (): Promise<void> => {
    const { geoJsonParams } = testData as { geoJsonParams: IGeoJsonParam },
      spy = vi.spyOn(apiService, 'getGeoJsonFeatureCollection')
    await apiService.getGeoJsonFeatureCollection(geoJsonParams, credentials, window.jwtToken)
    expect(spy).toBeCalled()
    expect(spy).toBeCalledWith(geoJsonParams, credentials, window.jwtToken)
    expect(spy).toHaveReturned()
  })

  test('setMapboxAccessToken method should be called with a return', async (): Promise<void> => {
    const spy = vi.spyOn(apiService, 'getMapboxAccessToken')
    await apiService.getMapboxAccessToken(credentials, window.jwtToken)
    expect(spy).toBeCalled()
    expect(spy).toBeCalledWith(credentials, window.jwtToken)
    expect(spy).toHaveReturned()
  })
})
