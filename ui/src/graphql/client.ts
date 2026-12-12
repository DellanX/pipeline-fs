import { GraphQLClient } from 'graphql-request';

/**
 * `graphql-request` parses the endpoint with `new URL(...)`, which rejects
 * relative paths like `/graph/v1/graphql`. Resolve the path against the
 * configured API base, falling back to the page origin when no base is set.
 */
function resolveEndpoint(): string {
  const configured = (import.meta.env.VITE_API_URL ?? '').trim();
  const origin = typeof window !== 'undefined' ? window.location.origin : '';
  const base = configured || origin;

  if (!base) return '/graph/v1/graphql';

  try {
    return new URL('/graph/v1/graphql', base).toString();
  } catch {
    return '/graph/v1/graphql';
  }
}

export const graphqlEndpoint = resolveEndpoint();

export const graphqlClient = new GraphQLClient(graphqlEndpoint);
