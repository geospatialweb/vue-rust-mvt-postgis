import { Container } from 'typedi'

import { AdminService, AuthenticationService, CredentialsService } from '@/services'
import { testData } from '@/test'

import type { ICredentialsState } from '@/interfaces'

describe('AuthenticationService test suite', (): void => {
  const { credentials } = testData as { credentials: ICredentialsState }

  beforeEach(async (): Promise<void> => {
    const { registerUser } = Container.get(CredentialsService)
    await registerUser(credentials)
  })

  afterEach(async (): Promise<void> => {
    const { deleteUser } = Container.get(AdminService)
    await deleteUser(credentials, window.token)
  })

  test('login method should be called', async (): Promise<void> => {
    const authenticationService = Container.get(AuthenticationService),
      spy = vi.spyOn(authenticationService, 'login')
    await authenticationService.login(credentials)
    expect(spy).toBeCalled()
    expect(spy).toBeCalledWith(credentials)
  })
})
