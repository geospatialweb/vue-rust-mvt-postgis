import { Service } from 'typedi'

import { Env } from '@/constants'

import type { EnvHashmap } from '@/types'

@Service()
export default class EnvService {
  #envHashmap: EnvHashmap

  constructor() {
    this.#envHashmap = {}
    this.#createEnvHashmap()
  }

  get env(): EnvHashmap {
    return this.#envHashmap
  }

  #createEnvHashmap(): void {
    this.#envHashmap = {
      [Env.AdminPathPrefix]: this.#importMetaEnv(Env.AdminPathPrefix),
      [Env.ApiBaseUrlDev]: this.#importMetaEnv(Env.ApiBaseUrlDev),
      [Env.ApiBaseUrlProd]: this.#importMetaEnv(Env.ApiBaseUrlProd),
      [Env.ApiPathPrefix]: this.#importMetaEnv(Env.ApiPathPrefix),
      [Env.CredentialsPathPrefix]: this.#importMetaEnv(Env.CredentialsPathPrefix),
      [Env.DeleteUserEndpoint]: this.#importMetaEnv(Env.DeleteUserEndpoint),
      [Env.GetGeojsonFeatureCollectionEndpoint]: this.#importMetaEnv(Env.GetGeojsonFeatureCollectionEndpoint),
      [Env.GetJwtEndpoint]: this.#importMetaEnv(Env.GetJwtEndpoint),
      [Env.GetUserEndpoint]: this.#importMetaEnv(Env.GetUserEndpoint),
      [Env.HexagonLayerDataUrl]: this.#importMetaEnv(Env.HexagonLayerDataUrl),
      [Env.MapboxAccessToken]: this.#importMetaEnv(Env.MapboxAccessToken),
      [Env.RegisterUserEndpoint]: this.#importMetaEnv(Env.RegisterUserEndpoint),
      [Env.UpdatePasswordEndpoint]: this.#importMetaEnv(Env.UpdatePasswordEndpoint),
      [Env.VerifyPasswordEndpoint]: this.#importMetaEnv(Env.VerifyPasswordEndpoint),
      [Env.VerifyUsernameEndpoint]: this.#importMetaEnv(Env.VerifyUsernameEndpoint)
    }
  }

  #importMetaEnv(str: string): string {
    return import.meta.env[import.meta.env.VITE_.concat('', this.#convertCamelCaseToUpperSnakeCase(str))]
  }

  #convertCamelCaseToUpperSnakeCase(str: string): string {
    return str
      .replace(/([a-z0-9])([A-Z])/g, '$1_$2')
      .replace(/([A-Z])([A-Z][a-z])/g, '$1_$2')
      .toUpperCase()
  }

  // Google AI Explanation of the Regular Expressions:
  //   replace(/([a-z0-9])([A-Z])/g, '$1_$2'):
  //     ([a-z0-9]): This captures a lowercase letter or a digit (Group 1).
  //     [A-Z]): This captures an uppercase letter (Group 2).
  //     g: The global flag ensures all occurrences are replaced.
  //     '$1_$2': This replaces the matched pattern with Group 1, an underscore, and then Group 2. This handles cases like thisIs becoming this_Is.

  //   replace(/([A-Z])([A-Z][a-z])/g, '$1_$2'):
  //     ([A-Z]): This captures an uppercase letter (Group 1).
  //     ([A-Z][a-z]): This captures an uppercase letter followed by a lowercase letter (Group 2).
  //     g: The global flag.
  //     '$1_$2': This replaces the matched pattern with Group 1, an underscore, and then Group 2. This handles cases like HTTPResponse becoming HT_TPResponse (after the first regex, HTTP_Response), then correctly HTTP_Response. This helps in correctly breaking up acronyms.
}
