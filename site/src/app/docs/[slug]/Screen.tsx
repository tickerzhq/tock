import { readerPage } from "@/lib/readerPage";

const page = readerPage("docs");
export const generateStaticParams = page.generateStaticParams;
export const generateMetadata = page.generateMetadata;
export const Doc = page.Page;
