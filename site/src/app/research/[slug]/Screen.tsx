import { readerPage } from "@/lib/readerPage";

const page = readerPage("research");
export const generateStaticParams = page.generateStaticParams;
export const generateMetadata = page.generateMetadata;
export const Study = page.Page;
