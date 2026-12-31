"use client";

import { useRef, useState } from "react";
import Glyph from "./ui/Glyph";

/** A film's still with one button on it. The film loads, and gets the browser's controls, when a reader presses play. */
export default function Film({ src, still, title, line }: { src: string; still: string; title: string; line: string }) {
  const video = useRef<HTMLVideoElement>(null), [on, setOn] = useState(false);
  const play = () => {
    setOn(true);
    video.current?.focus();
    // A browser that will not start it by itself still shows the controls.
    void video.current?.play().catch(() => undefined);
  };
  return (
    <div className="relative">
      <video ref={video} controls={on} playsInline preload="none" width={1280} height={720} tabIndex={on ? 0 : -1}
        aria-label={`${title}. ${line}`} poster={still} src={src} className="block h-auto w-full bg-page" />
      {on ? null : (
        <button type="button" onClick={play} aria-label={`Play ${title}`} className="absolute inset-0 flex cursor-pointer items-end border-0 bg-transparent p-4">
          <span className="flex min-h-11 items-center gap-2 rounded-control bg-ink px-5 font-sans text-small font-medium text-page"><Glyph name="play" /> Play</span>
        </button>
      )}
    </div>
  );
}
