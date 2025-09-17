module.exports = {
  root: true,
  env: {
    browser: true
  },
  extends: [
    'eslint:recommended',
    'plugin:@typescript-eslint/strict',
    'plugin:jest-dom/recommended',
    'plugin:testing-library/dom',
    'plugin:prettier/recommended'
  ],
  ignorePatterns: ['.*', '*.config.js', 'node_modules', 'static'],
  parser: '@typescript-eslint/parser',
  parserOptions: {
    ecmaFeatures: {
      jsx: true
    },
    ecmaVersion: 2022,
    project: ['./tsconfig.json'],
    tsconfigRootDir: __dirname
  },
  plugins: ['@typescript-eslint', 'jest-dom', 'prettier', 'testing-library'],
  rules: {
    '@typescript-eslint/no-unused-expressions': 'off',
    'testing-library/no-node-access': 'off'
  }
}
