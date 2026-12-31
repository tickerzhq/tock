import { CARD, CARD_TYPE, about, card } from "@/lib/card";

const page = "/research";
const line = "Research. Every question, and its answer.";

export const alt = about(page, line);
export const size = CARD;
export const contentType = CARD_TYPE;

export default () => card({ page, line });
