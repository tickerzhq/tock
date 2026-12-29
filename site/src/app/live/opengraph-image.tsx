import { CARD, CARD_TYPE, about, card } from "@/lib/card";

const page = "/live";
const line = "Watch two AIs talk.";

export const alt = about(page, line);
export const size = CARD;
export const contentType = CARD_TYPE;

export default () => card({ page, line });
