export interface StageSpace {
    index: number | null;
    path: string;
    filesystemId: number | null;
    /** Filesystem capacity for the mount backing this directory. */
    totalBytes: number | null;
    /** Space used on the filesystem backing this directory. */
    usedBytes: number | null;
    availableBytes: number | null;
    error: string | null;
}
