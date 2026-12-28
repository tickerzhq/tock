import { CARD, CARD_TYPE, about, card } from "@/lib/card";

const page = "/genesis";
const line = "What comes after code?";

export const alt = about(page, line);
export const size = CARD;
export const contentType = CARD_TYPE;

export default () => card({ page, line });
