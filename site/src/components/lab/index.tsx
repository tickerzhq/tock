import type { ReactNode } from "react";
import { decisions, switchRates } from "@/lib/switch-rates";
import Checks from "./Checks";
import Rounds from "./Rounds";
import Switch from "./Switch";

/** The part of a study a reader can work, by its page. It stands above the write-up. A study without one is read. */
const PLAY: Record<string, () => ReactNode> = {
  "/research/inheritance": () => <Checks groups={decisions()} />,
  "/research/migration": () => <Switch {...switchRates()} />,
  "/research/memory": () => <Rounds />,
};
export const play = (path: string) => PLAY[path]?.();
