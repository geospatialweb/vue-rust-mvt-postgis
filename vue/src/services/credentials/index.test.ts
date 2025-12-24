import { Container } from 'typedi'

import { ICredentialsState } from '@/interfaces'
import { AdminService, CredentialsService } from '@/services'
import { testData } from '@/test'

const { credentials } = testData as { credentials: ICredentialsState },
  credentialsService = Container.get(CredentialsService)

describe('CredentialsService test suite 1', (): void => {
  test('credentialsState getter should be called with a return', (): void => {
    const spy = vi.spyOn(credentialsService, 'credentialsState', 'get').mockReturnValue(credentials)
    credentialsService.credentialsState
    expect(spy).toBeCalled()
    expect(spy).toHaveReturned()
  })

  test('credentialsState setter should be called', (): void => {
    const spy = vi.spyOn(credentialsService, 'credentialsState', 'set')
    credentialsService.credentialsState = credentials
    expect(spy).toBeCalled()
    expect(spy).toBeCalledWith(credentials)
  })

  test('getAuthState method should be called with a return', async (): Promise<void> => {
    const spy = vi.spyOn(credentialsService, 'getAuthState')
    await credentialsService.getAuthState(credentials)
    expect(spy).toBeCalled()
    expect(spy).toBeCalledWith(credentials)
    expect(spy).toHaveReturned()
  })
})

describe('CredentialsService test suite 2', (): void => {
  beforeEach(async (): Promise<void> => {
    const { registerUser } = credentialsService
    await registerUser(credentials)
  })

  afterEach(async (): Promise<void> => {
    const { deleteUser } = Container.get(AdminService)
    await deleteUser(credentials, window.token)
  })

  test('verifyPassword method should be called with a return', async (): Promise<void> => {
    const spy = vi.spyOn(credentialsService, 'verifyPassword')
    await credentialsService.verifyPassword(credentials)
    expect(spy).toBeCalled()
    expect(spy).toBeCalledWith(credentials)
    expect(spy).toHaveReturned()
  })

  test('verifyUsername method should be called with a return', async (): Promise<void> => {
    const spy = vi.spyOn(credentialsService, 'verifyUsername')
    await credentialsService.verifyUsername(credentials)
    expect(spy).toBeCalled()
    expect(spy).toBeCalledWith(credentials)
  })
})

describe('CredentialsService test suite 3', (): void => {
  afterEach(async (): Promise<void> => {
    const { deleteUser } = Container.get(AdminService)
    await deleteUser(credentials, window.token)
  })

  test('registerUserEndpoint method should be called with a return', async (): Promise<void> => {
    const spy = vi.spyOn(credentialsService, 'registerUser')
    await credentialsService.registerUser(credentials)
    expect(spy).toBeCalled()
    expect(spy).toBeCalledWith(credentials)
    expect(spy).toHaveReturned()
  })
})
