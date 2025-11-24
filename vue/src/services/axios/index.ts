import axios from 'axios'
import { Container, Service } from 'typedi'

import { Axios } from '@/enums'
import { EnvService } from '@/services'

import type { AxiosInstance, AxiosStatic } from 'axios'

@Service()
export default class AxiosService {
  #axios: AxiosStatic
  #httpClient: AxiosInstance

  constructor() {
    this.#axios = axios
    this.#httpClient = this.#createHttpClient()
  }

  get httpClient(): AxiosInstance {
    return this.#httpClient
  }

  #createHttpClient(): AxiosInstance {
    return this.#axios.create({
      baseURL: this.#setBaseURL(),
      headers: { Accept: Axios.AcceptHeader },
      timeout: Number(Axios.Timeout)
    })
  }

  #setBaseURL(): string {
    const { env } = Container.get(EnvService)
    if (import.meta.env.DEV) return env.apiBaseUrlDev
    return env.apiBaseUrlProd
  }
}
