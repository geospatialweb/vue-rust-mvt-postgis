import { Container } from 'typedi'

import { LayerService } from '@/services'
import { testData } from '@/test'

describe('LayerService test suite', (): void => {
  const layerService = Container.get(LayerService)

  test('layerFeatureCollections getter should be called with a return', (): void => {
    const spy = vi.spyOn(layerService, 'layerFeatureCollections', 'get')
    layerService.layerFeatureCollections
    expect(spy).toBeCalled()
    expect(spy).toHaveReturned()
  })
  test('layers getter should be called with a return', (): void => {
    const spy = vi.spyOn(layerService, 'layers', 'get')
    layerService.layers
    expect(spy).toBeCalled()
    expect(spy).toHaveReturned()
  })

  test('layersHashmap getter should be called with a return', (): void => {
    const spy = vi.spyOn(layerService, 'layersHashmap', 'get')
    layerService.layersHashmap
    expect(spy).toBeCalled()
    expect(spy).toHaveReturned()
  })

  test('setLayerFeatureCollections method should be called', async (): Promise<void> => {
    const { jwtToken } = testData.jwtState,
      spy = vi.spyOn(layerService, 'setLayerFeatureCollections')
    await layerService.setLayerFeatureCollections(jwtToken)
    expect(spy).toBeCalled()
  })
})
