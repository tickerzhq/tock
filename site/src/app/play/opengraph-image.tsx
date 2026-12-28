import { CARD, CARD_TYPE, about, card } from "@/lib/card";

const page = "/play";
const line = "tock playground";

export const alt = about(page, line);
export const size = CARD;
export const contentType = CARD_TYPE;

export default () => card({ page, line });
