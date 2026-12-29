// @generated from web/reading.tock by npm run web. Edit the .tock source.
import { Layout, Sealed, Kernels, Refusals, Recount, Replay } from "./Screen";
import { pageMeta } from "@/lib/meta";

export const metadata = pageMeta({
  "path": "/proofs",
  "title": "proofs",
  "description": "Check tock without trusting us: Lean proofs that six outside kernels accept, an answer with a proof your browser checks, and real hacks the compiler refuses."
});

export default function Page() {
  return (
    <Layout>
      <Sealed />
      <Kernels title={"Six other checkers agree."} description={"A proof checked only by the people who wrote it is easy to doubt. So checkers other people built read every one, and each had to refuse a false proof first."} source={{"href":"/docs/outside","label":"Run them yourself"}} />
      <Refusals />
      <Recount title={"What it does for Tickerz."} description={"Tickerz counts jobs, inflation and city records with tock. Drop a record and watch the count break."} period={"New Orleans · October 2026 · Display only"} indexes={[{"ticker":"PERM","label":"Permit filings"},{"ticker":"STRPA","label":"Short-term rental applications"}]} series={[{"ticker":"JOBS","label":"Payroll change"},{"ticker":"UNEMP","label":"Unemployment"},{"ticker":"CPI","label":"Monthly inflation"},{"ticker":"CORECPI","label":"Core inflation, monthly"}]} csv={{"href":"/play/lean","label":"Try a proof"}} sources={{"href":"https://tickerz.com/recount#cities","label":"Data sources"}} />
      <Replay title={"Prove a count."} description={"Give it a spreadsheet. It counts the rows for each day and writes a proof of the totals that Lean checks."} source={{"href":"/play/lean","label":"Try your own file"}} />
    </Layout>
  );
}
