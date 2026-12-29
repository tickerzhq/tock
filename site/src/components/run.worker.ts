import { run } from "@/generated/interpreter";

self.onmessage = ({ data }: MessageEvent<{ id: number; source: string; input: unknown }>) => {
  const start = performance.now();
  try {
    const answer = run(data.source, data.input);
    self.postMessage({ id: data.id, answer, ms: performance.now() - start });
  } catch (error) {
    self.postMessage({ id: data.id, error: error instanceof Error ? error.message : String(error) });
  }
};
