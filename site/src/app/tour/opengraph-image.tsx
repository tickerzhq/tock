import { CARD, CARD_TYPE, about, card } from "@/lib/card";

const page = "/tour";
const line = "Learn by breaking it.";

export const alt = about(page, line);
export const size = CARD;
export const contentType = CARD_TYPE;

export default () => card({ page, line });
