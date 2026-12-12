import { useQuery } from '@pinia/colada';
import { ConfigDocument } from '@/graphql/generated/graphql';
import { graphqlClient } from '@/graphql/client';

export function useConfigQuery() {
  return useQuery({
    key: ['config'],
    query: () =>
      graphqlClient.request(ConfigDocument).then((r) => r.config),
  });
}
