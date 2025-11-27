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
    const { register } = Container.get(CredentialsService)
    await register(credentials)
  })

  afterEach(async (): Promise<void> => {
    const { deleteUser } = Container.get(AdminService)
    await deleteUser(credentials, window.jwtToken)
  })

  test('get method should be called with a return', async (): Promise<void> => {
    const { env } = Container.get(EnvService),
      query = <HttpRequest>{ params: { username, role } },
      endpoint = `${env.adminPathPrefix}${env.GetUserEndpoint}`,
      spy = vi.spyOn(httpService, 'get')
    await httpService.get(endpoint, query, window.jwtToken)
    expect(spy).toBeCalled()
    expect(spy).toBeCalledWith(endpoint, query, window.jwtToken)
    expect(spy).toHaveReturned()
  })

  test('patch method should be called with a return', async (): Promise<void> => {
    const { env } = Container.get(EnvService),
      body = <HttpRequest>{ username, password, role },
      endpoint = `${env.adminPathPrefix}${env.UpdatePasswordEndpoint}`,
      spy = vi.spyOn(httpService, 'patch')
    await httpService.patch(endpoint, body, window.jwtToken)
    expect(spy).toBeCalled()
    expect(spy).toBeCalledWith(endpoint, body, window.jwtToken)
    expect(spy).toHaveReturned()
  })
})

describe('HttpService test suite 2', (): void => {
  test('post method should be called with a return', async (): Promise<void> => {
    const { env } = Container.get(EnvService),
      body = <HttpRequest>{ username, password, role },
      endpoint = `${env.credentialsPathPrefix}${env.RegisterEndpoint}`,
      spy = vi.spyOn(httpService, 'post')
    await httpService.post(endpoint, body)
    expect(spy).toBeCalled()
    expect(spy).toBeCalledWith(endpoint, body)
    expect(spy).toHaveReturned()
  })

  test('delete method should be called with a return', async (): Promise<void> => {
    const { env } = Container.get(EnvService),
      query = <HttpRequest>{ params: { username, role } },
      endpoint = `${env.adminPathPrefix}${env.DeleteUserEndpoint}`,
      spy = vi.spyOn(httpService, 'delete')
    await httpService.delete(endpoint, query, window.jwtToken)
    expect(spy).toBeCalled()
    expect(spy).toBeCalledWith(endpoint, query, window.jwtToken)
    expect(spy).toHaveReturned()
  })
})
