import { useQuery } from '@pinia/colada';
import { StagesDocument, type StagesQuery } from '@/graphql/generated/graphql';
import { graphqlClient } from '@/graphql/client';
import type { StageSpace } from '@/types/StageSpace';
import type { CapacitySummary, StagesResponse } from '@/types/StagesResponse';

type StageMount = StagesQuery['config']['root'];

function toStageSpace(index: number | null, mount: StageMount): StageSpace {
  return {
    index,
    path: mount.path,
    filesystemId: mount.filesystem,
    totalBytes: mount.totalBytes,
    usedBytes: mount.usedBytes,
    availableBytes: Math.max(0, mount.totalBytes - mount.usedBytes),
    error: null,
  };
}

function summarizeCapacity(spaces: StageSpace[]): CapacitySummary {
  // Several stages can live on the same filesystem; count each device once.
  const filesystems = new Map<number, StageSpace>();

  for (const space of spaces) {
    if (
      space.filesystemId == null ||
      space.totalBytes == null ||
      space.usedBytes == null ||
      filesystems.has(space.filesystemId)
    ) {
      continue;
    }

    filesystems.set(space.filesystemId, space);
  }

  const summary: CapacitySummary = {
    filesystemCount: filesystems.size,
    totalBytes: 0,
    usedBytes: 0,
    availableBytes: 0,
  };

  for (const space of filesystems.values()) {
    summary.totalBytes += space.totalBytes ?? 0;
    summary.usedBytes += space.usedBytes ?? 0;
    summary.availableBytes += space.availableBytes ?? 0;
  }

  return summary;
}

function buildResponse(result: StagesQuery): StagesResponse {
  // The IO view is the root mount. The configured stages are the anchor
  // followed by the pipeline nodes.
  const stages = [
    toStageSpace(0, result.config.anchor),
    ...result.config.nodes.map((node, index) => toStageSpace(index + 1, node)),
  ];
  const ioDirectory = toStageSpace(null, result.config.root);

  return {
    stages,
    ioDirectory,
    ioError: null,
    totalCapacity: summarizeCapacity([...stages, ioDirectory]),
    stageCapacity: summarizeCapacity(stages),
  };
}

export function useStagesQuery() {
  return useQuery({
    key: ['config', 'stages'],
    query: () => graphqlClient.request(StagesDocument).then(buildResponse),
  });
}
