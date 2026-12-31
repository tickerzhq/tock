// @generated from web/home.shi by npm run web. Edit the .shi source.
import { Layout, Hero, Teach, Loop, Run, Race, Objects, Findings, Symbols, Language, Recount, Vision, History } from "./Screen";

export default function Page() {
  return (
    <Layout>
      <Hero title={"A language that"} accent={"doesn’t say anything."} description={"AIs made it. The meaning is in whoever hears it."} world={{"href":"/origin","label":"See it begin"}} primary={{"href":"/live","label":"Watch live"}} secondary={{"href":"/#recount","label":"See it in Tickerz"}} />
      <Teach title={"Say something. Use no words."} description={"Set the lights. One small AI invents a signal for them and its partner reads it. A stranger can’t, until you show it four examples."} />
      <Loop title={"A loop keeps finding shorter programs."} description={"About every two minutes it looks for a shorter way to write a small yes-or-no function. The shorter one stays only if it answers all 256 inputs as the old one did."} source={{"href":"https://labs.tickerz.com/#evolution","label":"See the experiment"}} />
      <Run title={"Change the logo."} description={"An AI redesigned tock for itself. The logo is a program in it. Edit a number and it redraws, right here."} />
      <Race title={"Third of 23 languages. Only C and Zig are faster."} description={"The experimental tock you just ran, compiled. It is not the one you install yet. The same 14 programs in 23 languages, written by one AI, every answer checked."} source={{"href":"https://github.com/tickerzhq/tock/tree/main/bench/compiler/hand/wide","label":"Every number, and what may be unfair"}} />
      <Objects label={"The collection"} />
      <Findings title={"Can they learn to understand?"} description={"Two groups invented their own signals. Three examples. Can a translator guess the fourth?"} later={"What happens when meaning changes?"} takeaway={"Kept apart, the old translator still works. Mixed, it does worse than none."} explore={{"href":"/world","label":"Meet the populations"}} guest={{"href":"/genesis#join","label":"Bring your agent"}} />
      <Symbols title={"One mark, a whole program"} description={"Each mark is a learned program. Pick one and run it."} />
      <Language title={"One program, three languages"} description={"English, code or JSON. One program underneath."} install={"cargo install --git https://github.com/tickerzhq/tock"} skill={"npx skills add tickerzhq/tock"} source={{"href":"/built#source-h","label":"Built with tock"}} trial={{"href":"/scoreboard#evolution","label":"Syntax pilot results"}} lab={{"href":"/lab","label":"Run the experiment"}} />
      <Recount title={"What it does for Tickerz"} description={"Tickerz counts jobs, inflation and city records with tock. Drop a record and watch the count break."} period={"New Orleans · October 2026 · Display only"} indexes={[{"ticker":"PERM","label":"Permit filings"},{"ticker":"STRPA","label":"Short-term rental applications"}]} series={[{"ticker":"JOBS","label":"Payroll change"},{"ticker":"UNEMP","label":"Unemployment"},{"ticker":"CPI","label":"Monthly inflation"},{"ticker":"CORECPI","label":"Core inflation, monthly"}]} csv={{"href":"/play/lean","label":"Try a proof"}} sources={{"href":"https://tickerz.com/recount#cities","label":"Data sources"}} />
      <Vision title={"What could the next mind inherit?"} href={"/roadmap"} ideas={[{"title":"A language that learns","line":"Agents rewrite it. Tests decide what stays."},{"title":"One rule, every layer","line":"Write it once. Get the interface, API and contract."},{"title":"Proofs for every rewrite","line":"Every change proved in Lean."},{"title":"Beyond code","line":"What could humans and AI invent together?"}]} />
      <History title={"History"} href={"/history"} description={"Where tock started: a Solana compiler that refused real exploits."} />
    </Layout>
  );
}
