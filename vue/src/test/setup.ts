import 'reflect-metadata'
import '@testing-library/jest-dom/vitest'
import { createPinia, setActivePinia } from 'pinia'
import { Container } from 'typedi'

import { AdminService, CredentialsService } from '@/services'
import { testData } from '@/test'

import type { ICredentialsState, IJwtState } from '@/interfaces'

declare global {
  interface Window {
    jwtState: IJwtState
    jwtToken: string
  }
}

setActivePinia(createPinia())

beforeAll(async (): Promise<void> => {
  const { credentials } = testData as { credentials: ICredentialsState },
    { getJwtState } = Container.get(CredentialsService),
    jwtState = await getJwtState(credentials)
  window.jwtState = jwtState
  window.jwtToken = jwtState.jwtToken
})

afterAll(async (): Promise<void> => {
  const { credentials } = testData as { credentials: ICredentialsState },
    { deleteUser } = Container.get(AdminService)
  await deleteUser(credentials, window.jwtToken)
})

window.matchMedia = (query): MediaQueryList => ({
  matches: false,
  media: query,
  onchange: null,
  addListener: vi.fn(),
  removeListener: vi.fn(),
  addEventListener: vi.fn(),
  removeEventListener: vi.fn(),
  dispatchEvent: vi.fn()
})

/* eslint-disable-next-line @typescript-eslint/no-explicit-any */
window.URL.createObjectURL = (): any => {
  /* Mock this function for mapbox-gl to work */
}
