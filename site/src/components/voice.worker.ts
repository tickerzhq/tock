import made from "@/generated/voice.json";
import { voice, type Who } from "@/lib/voice";

export type Asked = { picture: { who: Who; open: number; size: number } } | { knock: { turned: boolean; n: number } };

const ready = fetch(made.wasm)
  .then((r) => (r.ok ? r.arrayBuffer() : Promise.reject(new Error(`the voice answered ${r.status}`))))
  .then((bytes) => WebAssembly.instantiate(bytes, {}))
  .then(({ instance }) => voice(instance.exports));

self.onmessage = async ({ data }: MessageEvent<Asked>) => {
  try {
    const speaks = await ready;
    if ("picture" in data) {
      const { who, open, size } = data.picture, pixels = speaks.picture(who, open, size);
      self.postMessage({ who, open, size, pixels }, { transfer: [pixels.buffer] });
    } else {
      const { turned, n } = data.knock, sound = speaks.knock(turned, n);
      self.postMessage({ turned, sound }, { transfer: [sound.buffer] });
    }
  } catch (error) {
    self.postMessage({ error: error instanceof Error ? error.message : String(error) });
  }
};
