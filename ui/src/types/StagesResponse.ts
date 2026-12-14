import type { StageSpace } from './StageSpace';

export interface CapacitySummary {
    filesystemCount: number;
    totalBytes: number;
    usedBytes: number;
    availableBytes: number;
}

export interface StagesResponse {
    stages: StageSpace[];
    ioDirectory: StageSpace | null;
    ioError: string | null;
    /** Unique filesystems backing the IO view and every stage directory. */
    totalCapacity: CapacitySummary;
    /** Unique filesystems backing the stage directories (IO view excluded). */
    stageCapacity: CapacitySummary;
}
