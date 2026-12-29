import { readerPage } from "@/lib/readerPage";

const page = readerPage("benchmarks");
export const generateStaticParams = page.generateStaticParams;
export const generateMetadata = page.generateMetadata;
export const Benchmark = page.Page;
