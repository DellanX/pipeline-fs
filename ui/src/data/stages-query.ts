import { GraphQLClient } from 'graphql-request';
import { useQuery } from '@pinia/colada';
import { StagesDocument } from '@/graphql/generated/graphql';


const client = new GraphQLClient('/graph/v1/grahql');

export function useStagesQuery() {
    return useQuery({
        key: ['config', 'stages'],
        query: () =>
            client
                .request(StagesDocument)
                .then(r => r.config.nodes)
    })
}
