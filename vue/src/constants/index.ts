export const Auth = {
  Forbidden: 403,
  Unauthorized: 401
} as const

export const Axios = {
  AcceptHeader: 'application/json',
  Timeout: 2000
} as const

export const Color = {
  Red: '\x1b[31m%s\x1b[0m'
} as const

export const Env = {
  AdminPathPrefix: 'adminPathPrefix',
  ApiBaseUrlDev: 'apiBaseUrlDev',
  ApiBaseUrlProd: 'apiBaseUrlProd',
  ApiPathPrefix: 'apiPathPrefix',
  CredentialsPathPrefix: 'credentialsPathPrefix',
  DeleteUserEndpoint: 'deleteUserEndpoint',
  GetAuthEndpoint: 'getAuthEndpoint',
  GetGeojsonEndpoint: 'getGeojsonEndpoint',
  GetUserEndpoint: 'getUserEndpoint',
  HexagonLayerDataUrl: 'hexagonLayerDataUrl',
  LoginEndpoint: 'loginEndpoint',
  MapboxAccessToken: 'mapboxAccessToken',
  RegisterEndpoint: 'registerEndpoint',
  UpdatePasswordEndpoint: 'updatePasswordEndpoint',
  ValidateUserEndpoint: 'validateUserEndpoint'
} as const

export const Event = {
  Click: 'click',
  DrawModeChange: 'draw.modechange',
  Idle: 'idle',
  Load: 'load',
  Mouseenter: 'mouseenter',
  Mouseleave: 'mouseleave',
  Touchend: 'touchend',
  Touchstart: 'touchstart'
} as const

export const Header = {
  Authorization: 'Authorization',
  Bearer: 'Bearer'
} as const

export const Layer = {
  Biosphere: 'biosphere',
  BiosphereBorder: 'biosphere-border',
  Deckgl: 'deckgl',
  Hexagon: 'hexagon',
  Office: 'office',
  Places: 'places',
  Satellite: 'satellite',
  Sky: 'sky',
  Trails: 'trails'
} as const

export const LayerType = {
  Fill: 'fill',
  Line: 'line',
  Sky: 'sky',
  Vector: 'vector'
} as const

export const MapboxStyle = {
  Outdoors: 'outdoors',
  Satellite: 'satellite'
} as const

export const Role = {
  Admin: 'admin',
  User: 'user'
} as const

export const Route = {
  Deckgl: 'deckgl',
  Login: 'login',
  Mapbox: 'mapbox',
  PageNotFound: 'pageNotFound',
  Register: 'register'
} as const

export const State = {
  App: 'app',
  Auth: 'auth',
  Credentials: 'credentials',
  DeckglSettings: 'deckglSettings',
  HexagonLayer: 'hexagonLayer',
  HexagonLayerControllerSliderLabels: 'hexagonLayerControllerSliderLabels',
  LayerController: 'layerController',
  LayerVisibility: 'layerVisibility',
  MapboxSettings: 'mapboxSettings',
  MapboxStyle: 'mapboxStyle',
  MarkerVisibility: 'markerVisibility',
  Modal: 'modal'
} as const

export const Store = {
  State: 'state'
} as const

export const Visibility = {
  None: 'none',
  Visibility: 'visibility',
  Visible: 'visible'
} as const
