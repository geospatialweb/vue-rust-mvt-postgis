import { Container } from 'typedi'

import { AdminService, RegistrationService } from '@/services'
import { testData } from '@/test'

import type { ICredentialsState } from '@/interfaces'

describe('RegistrationService test suite', (): void => {
  test('register method should be called', async (): Promise<void> => {
    const { credentials } = testData as { credentials: ICredentialsState }

    afterEach(async (): Promise<void> => {
      const { deleteUser } = Container.get(AdminService)
      await deleteUser(credentials, window.jwtToken)
    })

    const registrationService = Container.get(RegistrationService),
      spy = vi.spyOn(registrationService, 'register')
    await registrationService.register(credentials)
    expect(spy).toBeCalled()
    expect(spy).toBeCalledWith(credentials)
  })
})
