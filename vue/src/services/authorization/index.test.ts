import { Container } from 'typedi'

import { AuthorizationService } from '@/services'

describe('AuthorizationService test suite', (): void => {
  const authorizationService = Container.get(AuthorizationService)

  test('jwtState getter should be called with a return', (): void => {
    const spy = vi.spyOn(authorizationService, 'jwtState', 'get').mockReturnValue(window.jwtState)
    authorizationService.jwtState
    expect(spy).toBeCalled()
    expect(spy).toHaveReturned()
  })

  test('jwtState setter should be called', (): void => {
    const spy = vi.spyOn(authorizationService, 'jwtState', 'set')
    authorizationService.jwtState = window.jwtState
    expect(spy).toBeCalled()
    expect(spy).toBeCalledWith(window.jwtState)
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
