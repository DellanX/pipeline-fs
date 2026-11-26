import { GraphQLClient } from 'graphql-request';
import { useQuery } from '@pinia/colada';
import { ConfigDocument } from '@/graphql/generated/graphql';

const client = new GraphQLClient('/graph/v1/graphql');

export function useConfigQuery() {
  return useQuery({
    key: ['config'],
    query: () =>
      client
        .request(ConfigDocument)
        .then(r => r.config)
})}
