import { useQuery } from '@pinia/colada';
import { StagesDocument } from '@/graphql/generated/graphql';
import { graphqlClient } from '@/graphql/client';

export function useStagesQuery() {
  return useQuery({
    key: ['config', 'stages'],
    query: () =>
      graphqlClient.request(StagesDocument).then((r) => r.config.nodes),
  });
}
