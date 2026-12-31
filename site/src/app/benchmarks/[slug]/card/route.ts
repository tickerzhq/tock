import { readerCard } from "@/lib/readerCard";

export const dynamic = "force-static";
export const dynamicParams = false;
export const { generateStaticParams, GET } = readerCard("benchmarks");
