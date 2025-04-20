import { Container } from 'typedi'

import { ApiService, CredentialsService } from '@/services'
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

describe('ApiService test suite 2', (): void => {
  beforeEach(async (): Promise<void> => {
    const { register } = Container.get(CredentialsService)
    await register(credentials)
  })

  afterEach(async (): Promise<void> => {
    await apiService.deleteUser(credentials, window.jwtToken)
  })

  test('getUser method should be called with a return', async (): Promise<void> => {
    const spy = vi.spyOn(apiService, 'getUser')
    await apiService.getUser(credentials, window.jwtToken)
    expect(spy).toBeCalled()
    expect(spy).toBeCalledWith(credentials, window.jwtToken)
    expect(spy).toHaveReturned()
  })

  test('updatePassword method should be called with a return', async (): Promise<void> => {
    const spy = vi.spyOn(apiService, 'updatePassword')
    await apiService.updatePassword(credentials, window.jwtToken)
    expect(spy).toBeCalled()
    expect(spy).toBeCalledWith(credentials, window.jwtToken)
    expect(spy).toHaveReturned()
  })
})

describe('ApiService test suite 3', (): void => {
  beforeEach(async (): Promise<void> => {
    const { register } = Container.get(CredentialsService)
    await register(credentials)
  })

  test('deleteUser method should be called with a return', async (): Promise<void> => {
    const spy = vi.spyOn(apiService, 'deleteUser')
    await apiService.deleteUser(credentials, window.jwtToken)
    expect(spy).toBeCalled()
    expect(spy).toBeCalledWith(credentials, window.jwtToken)
    expect(spy).toHaveReturned()
  })
})
