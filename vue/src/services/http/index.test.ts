import { Container } from 'typedi'

import { AdminService, CredentialsService, EnvService, HttpService } from '@/services'
import { testData } from '@/test'

import type { ICredentialsState } from '@/interfaces'
import type { HttpRequest } from '@/types'

/* prettier-ignore */
const { credentials, credentials: { username, password, role } } = testData as { credentials: ICredentialsState },
  httpService = Container.get(HttpService)

describe('HttpService test suite 1', (): void => {
  beforeEach(async (): Promise<void> => {
    const { registerUser } = Container.get(CredentialsService)
    await registerUser(credentials)
  })

  afterEach(async (): Promise<void> => {
    const { deleteUser } = Container.get(AdminService)
    await deleteUser(credentials, window.token)
  })

  test('get method should be called with a return', async (): Promise<void> => {
    const { env } = Container.get(EnvService),
      query = <HttpRequest>{ params: { username, role } },
      endpoint = `${env.adminPathPrefix}${env.getUserEndpoint}`,
      spy = vi.spyOn(httpService, 'get')
    await httpService.get(endpoint, query, window.token)
    expect(spy).toBeCalled()
    expect(spy).toBeCalledWith(endpoint, query, window.token)
    expect(spy).toHaveReturned()
  })

  test('patch method should be called with a return', async (): Promise<void> => {
    const { env } = Container.get(EnvService),
      body = <HttpRequest>{ username, password, role },
      endpoint = `${env.adminPathPrefix}${env.updatePasswordEndpoint}`,
      spy = vi.spyOn(httpService, 'patch')
    await httpService.patch(endpoint, body, window.token)
    expect(spy).toBeCalled()
    expect(spy).toBeCalledWith(endpoint, body, window.token)
    expect(spy).toHaveReturned()
  })
})

describe('HttpService test suite 2', (): void => {
  test('post method should be called with a return', async (): Promise<void> => {
    const { env } = Container.get(EnvService),
      body = <HttpRequest>{ username, password, role },
      endpoint = `${env.credentialsPathPrefix}${env.registerUserEndpoint}`,
      spy = vi.spyOn(httpService, 'post')
    await httpService.post(endpoint, body)
    expect(spy).toBeCalled()
    expect(spy).toBeCalledWith(endpoint, body)
    expect(spy).toHaveReturned()
  })

  test('delete method should be called with a return', async (): Promise<void> => {
    const { env } = Container.get(EnvService),
      query = <HttpRequest>{ params: { username, role } },
      endpoint = `${env.adminPathPrefix}${env.deleteUserEndpoint}`,
      spy = vi.spyOn(httpService, 'delete')
    await httpService.delete(endpoint, query, window.token)
    expect(spy).toBeCalled()
    expect(spy).toBeCalledWith(endpoint, query, window.token)
    expect(spy).toHaveReturned()
  })
})
