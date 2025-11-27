import { Container } from 'typedi'

import { CsvService, EnvService } from '@/services'

describe('CsvService test suite', (): void => {
  test('getCsvData method should be called with a return', async (): Promise<void> => {
    const csvService = Container.get(CsvService),
      { env } = Container.get(EnvService),
      url = env.hexagonLayerDataUrl,
      spy = vi.spyOn(csvService, 'getCsvData')
    await csvService.getCsvData(url)
    expect(spy).toBeCalled()
    expect(spy).toBeCalledWith(url)
    expect(spy).toHaveReturned()
  })
})
