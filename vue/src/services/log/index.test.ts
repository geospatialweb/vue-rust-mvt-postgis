import { Container } from 'typedi'

import { LogService } from '@/services'

describe('LogService test suite', (): void => {
  test('logErrorMessage method should be called', (): void => {
    const logService = Container.get(LogService),
      message = 'sample mapbox access token is missing error message log output',
      spy = vi.spyOn(logService, 'logErrorMessage')
    logService.logErrorMessage(message)
    expect(spy).toBeCalled()
    expect(spy).toBeCalledWith(message)
  })
})
