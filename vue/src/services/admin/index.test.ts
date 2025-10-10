import { Container } from 'typedi'

import { AdminService, CredentialsService } from '@/services'
import { testData } from '@/test'

import type { ICredentialsState } from '@/interfaces'

const { credentials } = testData as { credentials: ICredentialsState },
  adminService = Container.get(AdminService)

describe('AdminService test suite 1', (): void => {
  beforeEach(async (): Promise<void> => {
    const { register } = Container.get(CredentialsService)
    await register(credentials)
  })

  afterEach(async (): Promise<void> => {
    await adminService.deleteUser(credentials, window.jwtToken)
  })

  test('getUser method should be called with a return', async (): Promise<void> => {
    const spy = vi.spyOn(adminService, 'getUser')
    await adminService.getUser(credentials, window.jwtToken)
    expect(spy).toBeCalled()
    expect(spy).toBeCalledWith(credentials, window.jwtToken)
    expect(spy).toHaveReturned()
  })

  test('updatePassword method should be called with a return', async (): Promise<void> => {
    const spy = vi.spyOn(adminService, 'updatePassword')
    await adminService.updatePassword(credentials, window.jwtToken)
    expect(spy).toBeCalled()
    expect(spy).toBeCalledWith(credentials, window.jwtToken)
    expect(spy).toHaveReturned()
  })
})

describe('AdminService test suite 2', (): void => {
  beforeEach(async (): Promise<void> => {
    const { register } = Container.get(CredentialsService)
    await register(credentials)
  })

  test('deleteUser method should be called with a return', async (): Promise<void> => {
    const spy = vi.spyOn(adminService, 'deleteUser')
    await adminService.deleteUser(credentials, window.jwtToken)
    expect(spy).toBeCalled()
    expect(spy).toBeCalledWith(credentials, window.jwtToken)
    expect(spy).toHaveReturned()
  })
})
