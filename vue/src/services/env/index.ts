import { Service } from 'typedi'

import { Env } from '@/enums'

import type { EnvHashmap } from '@/types'

@Service()
export default class EnvService {
  #envHashmap = {}

  constructor() {
    this.#createEnvHashmap()
  }

  get env(): EnvHashmap {
    return this.#envHashmap
  }

  #createEnvHashmap(): void {
    this.#envHashmap = {
      [Env.AdminPathPrefix]: `${import.meta.env.VITE_ADMIN_PATH_PREFIX}`,
      [Env.ApiBaseUrlDev]: `${import.meta.env.VITE_API_BASE_URL_DEV}`,
      [Env.ApiBaseUrlProd]: `${import.meta.env.VITE_API_BASE_URL_PROD}`,
      [Env.ApiPathPrefix]: `${import.meta.env.VITE_API_PATH_PREFIX}`,
      [Env.CredentialsPathPrefix]: `${import.meta.env.VITE_CREDENTIALS_PATH_PREFIX}`,
      [Env.DeleteUserEndpoint]: `${import.meta.env.VITE_DELETE_USER_ENDPOINT}`,
      [Env.GetGeoJsonEndpoint]: `${import.meta.env.VITE_GET_GEOJSON_ENDPOINT}`,
      [Env.GetJwtEndpoint]: `${import.meta.env.VITE_GET_JWT_ENDPOINT}`,
      [Env.GetMapboxAccessTokenEndpoint]: `${import.meta.env.VITE_GET_MAPBOX_ACCESS_TOKEN_ENDPOINT}`,
      [Env.GetUserEndpoint]: `${import.meta.env.VITE_GET_USER_ENDPOINT}`,
      [Env.HexagonLayerDataUrl]: `${import.meta.env.VITE_HEXAGON_LAYER_DATA_URL}`,
      [Env.LoginEndpoint]: `${import.meta.env.VITE_LOGIN_ENDPOINT}`,
      [Env.RegisterEndpoint]: `${import.meta.env.VITE_REGISTER_ENDPOINT}`,
      [Env.UpdatePasswordEndpoint]: `${import.meta.env.VITE_UPDATE_PASSWORD_ENDPOINT}`,
      [Env.ValidateUserEndpoint]: `${import.meta.env.VITE_VALIDATE_USER_ENDPOINT}`
    }
  }
}
