export enum Auth {
  Forbidden = 403,
  Unauthorized = 401
}

export enum Axios {
  AcceptHeader = 'application/json',
  Timeout = 2000
}

export enum Color {
  Red = '\x1b[31m%s\x1b[0m'
}

export enum Env {
  AdminPathPrefix = 'adminPathPrefix',
  ApiBaseUrlDev = 'apiBaseUrlDev',
  ApiBaseUrlProd = 'apiBaseUrlProd',
  ApiPathPrefix = 'apiPathPrefix',
  CredentialsPathPrefix = 'credentialsPathPrefix',
  DeleteUserEndpoint = 'deleteUserEndpoint',
  GetGeojsonEndpoint = 'getGeojsonEndpoint',
  GetJwtEndpoint = 'getJwtEndpoint',
  GetMapboxAccessTokenEndpoint = 'getMapboxAccessTokenEndpoint',
  GetUserEndpoint = 'getUserEndpoint',
  HexagonLayerDataUrl = 'hexagonLayerDataUrl',
  LoginEndpoint = 'loginEndpoint',
  RegisterEndpoint = 'registerEndpoint',
  UpdatePasswordEndpoint = 'updatePasswordEndpoint',
  ValidateUserEndpoint = 'validateUserEndpoint',
  VITE_ = 'VITE_'
}

export enum Event {
  Click = 'click',
  DrawModeChange = 'draw.modechange',
  Idle = 'idle',
  Load = 'load',
  Mouseenter = 'mouseenter',
  Mouseleave = 'mouseleave',
  Touchend = 'touchend',
  Touchstart = 'touchstart'
}

export enum Header {
  Authorization = 'Authorization',
  Bearer = 'Bearer'
}

export enum Layer {
  Biosphere = 'biosphere',
  BiosphereBorder = 'biosphere-border',
  Deckgl = 'deckgl',
  Hexagon = 'hexagon',
  Office = 'office',
  Places = 'places',
  Satellite = 'satellite',
  Sky = 'sky',
  Trails = 'trails'
}

export enum LayerType {
  Fill = 'fill',
  Line = 'line',
  Sky = 'sky',
  Vector = 'vector'
}

export enum MapboxStyle {
  Outdoors = 'outdoors',
  Satellite = 'satellite'
}

export enum Role {
  Admin = 'admin',
  User = 'user'
}

export enum Route {
  Deckgl = 'deckgl',
  Login = 'login',
  Mapbox = 'mapbox',
  PageNotFound = 'pageNotFound',
  Register = 'register'
}

export enum State {
  App = 'app',
  Credentials = 'credentials',
  DeckglSettings = 'deckglSettings',
  HexagonLayer = 'hexagonLayer',
  HexagonLayerControllerSliderLabels = 'hexagonLayerControllerSliderLabels',
  Jwt = 'jwt',
  LayerController = 'layerController',
  LayerVisibility = 'layerVisibility',
  MapboxSettings = 'mapboxSettings',
  MapboxStyle = 'mapboxStyle',
  MarkerVisibility = 'markerVisibility',
  Modal = 'modal'
}

export enum Store {
  State = 'state'
}

export enum Visibility {
  None = 'none',
  Visibility = 'visibility',
  Visible = 'visible'
}
