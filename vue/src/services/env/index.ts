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
      [Env.AdminPathPrefix]: this.#importEnv(Env.AdminPathPrefix),
      [Env.ApiBaseUrlDev]: this.#importEnv(Env.ApiBaseUrlDev),
      [Env.ApiBaseUrlProd]: this.#importEnv(Env.ApiBaseUrlProd),
      [Env.ApiPathPrefix]: this.#importEnv(Env.ApiPathPrefix),
      [Env.CredentialsPathPrefix]: this.#importEnv(Env.CredentialsPathPrefix),
      [Env.DeleteUserEndpoint]: this.#importEnv(Env.DeleteUserEndpoint),
      [Env.GetGeojsonEndpoint]: this.#importEnv(Env.GetGeojsonEndpoint),
      [Env.GetJwtEndpoint]: this.#importEnv(Env.GetJwtEndpoint),
      [Env.GetMapboxAccessTokenEndpoint]: this.#importEnv(Env.GetMapboxAccessTokenEndpoint),
      [Env.GetUserEndpoint]: this.#importEnv(Env.GetUserEndpoint),
      [Env.HexagonLayerDataUrl]: this.#importEnv(Env.HexagonLayerDataUrl),
      [Env.LoginEndpoint]: this.#importEnv(Env.LoginEndpoint),
      [Env.RegisterEndpoint]: this.#importEnv(Env.RegisterEndpoint),
      [Env.UpdatePasswordEndpoint]: this.#importEnv(Env.UpdatePasswordEndpoint),
      [Env.ValidateUserEndpoint]: this.#importEnv(Env.ValidateUserEndpoint)
    }
  }

  #importEnv(str: string): string {
    return import.meta.env[Env.VITE_.concat('', this.#convertCamelCaseToUpperSnakeCase(str))]
  }

  #convertCamelCaseToUpperSnakeCase(str: string): string {
    /* prettier-ignore */
    const snakeCase = str
      .replace(/([a-z0-9])([A-Z])/g, '$1_$2')
      .replace(/([A-Z])([A-Z][a-z])/g, '$1_$2')
    return snakeCase.toUpperCase()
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
