import { CARD, CARD_TYPE, about, card } from "@/lib/card";

const page = "/lab";
const line = "Eight lights. No dictionary.";

export const alt = about(page, line);
export const size = CARD;
export const contentType = CARD_TYPE;

export default () => card({ page, line });
