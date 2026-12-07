/* Minimal ambient declarations required by runonweb's raw TypeScript sources under DOM lib */
interface GPU {
  requestAdapter(options?: Record<string, unknown>): Promise<{
    features?: { has(feature: string): boolean };
  } | null>;
}

declare const WorkerGlobalScope: unknown;
