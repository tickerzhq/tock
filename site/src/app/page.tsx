// @generated from web/home.tock by npm run web. Edit the .tock source.
import { Layout, Hero, Teach, Run, Race, Evolve, Loop, Proofs, Research, Start } from "./Screen";

export default function Page() {
  return (
    <Layout>
      <Hero title={"A language that"} accent={"doesn’t say anything."} description={"AIs made it. The meaning is in whoever hears it."} primary={{"href":"/docs/start","label":"Get started"}} secondary={{"href":"/origin","label":"See it begin"}} />
      <Teach title={"Say something. Use no words."} description={"Set the lights. One small AI invents a signal for them and its partner reads it. A stranger can’t, until you show it four examples."} />
      <Run title={"Change the logo."} description={"An AI redesigned tock for itself. The logo is a program in it. Edit a number and it redraws, right here."} />
      <Race title={"Level with C and Zig. Ahead of 20 others."} description={"The experimental tock you just ran, compiled. It is not the one you install yet. The same 14 programs in 23 languages, written by one AI, every answer checked. Its compiler was tuned on these. On 10 new ones, C is 2 times as fast."} source={{"href":"/benchmarks","label":"Every measure, every language"}} />
      <Evolve title={"It began with no words."} description={"Five experiments, from a signal to a compiler."} steps={[{"id":"practice","when":"Two small networks","title":"Two AIs agree on a signal.","line":"Nobody gave them one. They were only told how wrong the listener was. Red is a light it got wrong."},{"id":"short","when":"December 24, 2026","title":"Then AIs wrote programs.","line":"One mark, one step. Other AIs saw only examples, no words. They solved 46 of 48 new problems."},{"id":"versions","when":"The same day","title":"An AI rewrote tock.","line":"Three times. Programs went from 269 tokens on average to 123. New AIs read a short guide and got every one right."},{"id":"long","when":"December 25","title":"Then came a grammar.","line":"Now a mark can hold other marks: if, or else, done. AIs that were told nothing solved 128 of 128."},{"id":"speed","when":"The same day","title":"Then it was compiled.","line":"The same programs, 325 times as fast as they were."}]} source={{"href":"/research","label":"Every run, with its limits"}} />
      <Loop title={"A loop keeps finding shorter programs."} description={"About every two minutes it looks for a shorter way to write a small yes-or-no function. The shorter one stays only if it answers all 256 inputs as the old one did."} source={{"href":"/research/labs-methods#who-chooses-the-next-experiment","label":"See the experiment"}} />
      <Proofs title={"Don’t take our word for it."} description={"Other people’s checkers read the proofs. Your browser can check one now."} all={{"href":"/proofs","label":"Check it yourself"}} />
      <Research title={"What we just learned."} description={"Newest first. A study that failed says so in its first line."} all={{"href":"/research","label":"Every study"}} />
      <Start title={"Now write some."} description={"Install it, or give it to your AI."} install={"cargo install --git https://github.com/tickerzhq/tock"} skill={"npx skills add tickerzhq/tock"} links={[{"href":"/docs","label":"Read the docs"},{"href":"/play","label":"Open the playground"},{"href":"/tour","label":"Take the tour"}]} />
    </Layout>
  );
}
