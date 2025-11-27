import { Container } from 'typedi'

import { AuthorizationService } from '@/services'

describe('AuthorizationService test suite', (): void => {
  const authorizationService = Container.get(AuthorizationService)

  test('authState getter should be called with a return', (): void => {
    const spy = vi.spyOn(authorizationService, 'authState', 'get').mockReturnValue(window.authState)
    authorizationService.authState
    expect(spy).toBeCalled()
    expect(spy).toHaveReturned()
  })

  test('authState setter should be called', (): void => {
    const spy = vi.spyOn(authorizationService, 'authState', 'set')
    authorizationService.authState = window.authState
    expect(spy).toBeCalled()
    expect(spy).toBeCalledWith(window.authState)
  })

  test('mapboxAccessToken getter should be called with a return', (): void => {
    const spy = vi.spyOn(authorizationService, 'mapboxAccessToken', 'get')
    authorizationService.mapboxAccessToken
    expect(spy).toBeCalled()
    expect(spy).toHaveReturned()
  })

  test('setMapboxAccessToken method should be called', async (): Promise<void> => {
    const spy = vi.spyOn(authorizationService, 'setMapboxAccessToken')
    await authorizationService.setMapboxAccessToken()
    expect(spy).toBeCalled()
  })
})
