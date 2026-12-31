import { CARD, CARD_TYPE, about, card } from "@/lib/card";

const page = "/proofs";
const line = "Proofs. Check it without trusting us.";

export const alt = about(page, line);
export const size = CARD;
export const contentType = CARD_TYPE;

export default () => card({ page, line });
