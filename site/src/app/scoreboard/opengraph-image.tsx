import { CARD, CARD_TYPE, about, card } from "@/lib/card";

const page = "/scoreboard";
const line = "Four examples and strangers understand.";

export const alt = about(page, line);
export const size = CARD;
export const contentType = CARD_TYPE;

export default () => card({ page, line });
