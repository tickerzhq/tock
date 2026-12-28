import { CARD, CARD_TYPE, about, card } from "@/lib/card";

const page = "/keywords";
const line = "Every word it knows.";

export const alt = about(page, line);
export const size = CARD;
export const contentType = CARD_TYPE;

export default () => card({ page, line });
