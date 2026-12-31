import { CARD, CARD_TYPE, about, card } from "@/lib/card";

const page = "/use";
const line = "Use tock in your code and your agent.";

export const alt = about(page, line);
export const size = CARD;
export const contentType = CARD_TYPE;

export default () => card({ page, line });
