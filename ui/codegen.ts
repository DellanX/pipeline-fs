import type { CodegenConfig } from '@graphql-codegen/cli'

const config: CodegenConfig = {
  schema: 'http://localhost:8080/graph/v1/graphql',
  documents: ['src/**/*.graphql'],
  generates: {
    './src/graphql/generated/': {
      preset: 'client',
    },
  },
}

export default config