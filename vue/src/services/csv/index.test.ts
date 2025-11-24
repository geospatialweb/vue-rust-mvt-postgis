import { Container } from 'typedi'

import { CsvService } from '@/services'

describe('CsvService test suite', (): void => {
  test('getCsvData method should be called with a return', async (): Promise<void> => {
    const url = import.meta.env.VITE_HEXAGON_LAYER_DATA_URL,
      csvService = Container.get(CsvService),
      spy = vi.spyOn(csvService, 'getCsvData')
    await csvService.getCsvData(url)
    expect(spy).toBeCalled()
    expect(spy).toBeCalledWith(url)
    expect(spy).toHaveReturned()
  })
})
