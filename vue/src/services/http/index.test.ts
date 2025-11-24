import { Container } from 'typedi'

import { AdminService, CredentialsService, HttpService } from '@/services'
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
    const query = <HttpRequest>{ params: { role } },
      endpoint = `${import.meta.env.VITE_API_PATH_PREFIX}${import.meta.env.VITE_GET_MAPBOX_ACCESS_TOKEN_ENDPOINT}`,
      spy = vi.spyOn(httpService, 'get')
    await httpService.get(endpoint, query, window.jwtToken)
    expect(spy).toBeCalled()
    expect(spy).toBeCalledWith(endpoint, query, window.jwtToken)
    expect(spy).toHaveReturned()
  })

  test('patch method should be called with a return', async (): Promise<void> => {
    const body = <HttpRequest>{ username, password, role },
      endpoint = `${import.meta.env.VITE_ADMIN_PATH_PREFIX}${import.meta.env.VITE_UPDATE_PASSWORD_ENDPOINT}`,
      spy = vi.spyOn(httpService, 'patch')
    await httpService.patch(endpoint, body, window.jwtToken)
    expect(spy).toBeCalled()
    expect(spy).toBeCalledWith(endpoint, body, window.jwtToken)
    expect(spy).toHaveReturned()
  })
})

describe('HttpService test suite 2', (): void => {
  test('post method should be called with a return', async (): Promise<void> => {
    const body = <HttpRequest>{ username, password, role },
      endpoint = `${import.meta.env.VITE_CREDENTIALS_PATH_PREFIX}${import.meta.env.VITE_REGISTER_ENDPOINT}`,
      spy = vi.spyOn(httpService, 'post')
    await httpService.post(endpoint, body)
    expect(spy).toBeCalled()
    expect(spy).toBeCalledWith(endpoint, body)
    expect(spy).toHaveReturned()
  })

  test('delete method should be called with a return', async (): Promise<void> => {
    const query = <HttpRequest>{ params: { username, role } },
      endpoint = `${import.meta.env.VITE_ADMIN_PATH_PREFIX}${import.meta.env.VITE_DELETE_USER_ENDPOINT}`,
      spy = vi.spyOn(httpService, 'delete')
    await httpService.delete(endpoint, query, window.jwtToken)
    expect(spy).toBeCalled()
    expect(spy).toBeCalledWith(endpoint, query, window.jwtToken)
    expect(spy).toHaveReturned()
  })
})
