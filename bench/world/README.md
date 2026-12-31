# The first world

Can a language that AIs from two companies grow together be learned by fresh AIs of a company that took no part? Here the answer is judged by programs: a learner reads a message, names the steps it stands for, and those steps are run on lists nobody showed it.

**Yes, by the bar set before the run, with one large catch.** Run on 2026-12-31: 183 Bedrock calls, 0.47 USD, and 7 Claude calls. Four fresh Claude learners read 92 of 160 new messages right with the book the world grew, and 0 of 80 with the same book scrambled. Every message they missed was one an inventor wrote against the book's own rule. The catch: the book that won was founded by OpenAI's model in the first round and never rewritten by Alibaba's. So the two companies chose the language together, and one of them wrote it.

| right, of all answers | the grown book (`veiled`) | the same book scrambled | plain examples, no language |
|---|---|---|---|
| Claude (Anthropic), 4 and 2 learners | **92 of 160** | 0 of 80 | 19 of 20 |
| Ministral 3 8B (Mistral), 10 and 5 learners | 53 of 400 | 2 of 200 | 1 of 20 |
| the inventors, reading each other (`natives`) | 22 of 80 | | |

| | verdict by the rules below |
|---|---|
| Claude | **learned as well as its makers**: 57.5% against the natives' 27.5%, scrambled 0%, all 20 exam meanings, p < 0.0001 |
| Ministral | too weak to tell: 1 of 20 from plain examples |
| the question | **yes**, from the one family that could be told |

## What the world grew

The last best book spells each step with one mark and a meaning of two steps with two marks, in order. `◇` is sort, `◑` keep positives, so `◇◑` is sort then keep positives. Ten entries give the ten marks, and ten give pairs that show the order. Nothing in the book says so. The pilot's world, with another seed, came to the same kind of code with other marks.

That is the plainest language there could be: a word for each step and one rule for joining them. Both worlds found it, and the selection kept it, because it is what the other company could read.

## Where the messages were lost

| exam messages | written by the book's rule | Claude right |
|---|---|---|
| by gpt-oss-20b (OpenAI) | 20 of 20 | **80 of 80** |
| by qwen3-coder-30b (Alibaba) | 3 of 20 | 12 of 80, which is those 3, four times |

Alibaba's model wrote 17 of its 20 exam messages with marks the book never uses, such as `★` for "add up, then keep positives". No reader could know them. The Claude learners said so: "The marks △ ✚ ♠ ☆ ▽ ★ ♣ ✖ ♦ ♥ never appear in the examples, and all ten steps are already taken by other marks. Their meaning can't be determined" (`veiled-1`). Over the 23 messages that keep the rule, the four learners were right on all 92 answers.

So the stranger learned the language completely, and one of its two makers did not keep to it. That is also why the natives score low. qwen3-coder-30b read 21 of OpenAI's 40 messages right. gpt-oss-20b read 1 of Alibaba's 40, most of them in marks it had never seen, and 2 of its 4 reading calls ran out of 32,000 tokens.

## Read these numbers with care

- **One company wrote the language.** Book 3 came from gpt-oss-20b in round 1. It scored 43.8%, 75.0%, 56.2% and 62.5% in the four rounds, and led on its average every time. Alibaba's children of it reached 56.2% once (book 10, then 25.0%) and 50.0% once (book 7), and OpenAI's grandchildren 50.0% at best. None beat it. Alibaba took part as a reader, a judge and a writer of exam messages. The language was grown in the sense that both companies chose it. Its marks came from one.
- **The language is a code, not a grammar.** One mark a step and a fixed order. A learner that finds the ten marks has it all. This says that a language invented by models of one company and chosen by two can pass to a third. It says nothing about languages with more structure (bench/woven).
- **One family could be told.** Ministral named 1 of 20 meanings from plain examples, with no language at all. That fails the bar, though with the book it got 53 of 400 against 2 of 200 scrambled. So it picked up a little. As in bench/gpu and bench/nested, it is near the floor.
- **The learners are the same family as the one that set this up.** The Claude learners had no tools and saw only their prompt. The rules, the exam and the grader were written in a session of a Claude model too.
- **The scrambled control held here, and it can fail.** In bench/meaning a scramble of real pairs was undone by 4 of 10 learners (24 of 120). Here both Claude learners saw that "the example pairs do not equal their two marks joined together" and answered only what single marks supported: 0 of 80. A control whose results come from steps the language never has (abs, triple and so on) scored 0 of 120 there, and is the better control for the next run.
- **gpt-oss-20b ran out of room** on 11 of 183 calls, 2 of them natives reads. That lowers the natives' share, which the "as well as its makers" line is measured against. The pilot showed it, and the rules allowed no change after a pass.

## The pilot

58 calls, 0.17 USD. All five rules held: every round and the exam ran, the last book had 20 entries, 88% to 100% of each model's calls came back readable, both inventors wrote all 10 messages, and the natives were right twice. Its answers do not count. They are in `runs/pilot`.

The rules below were committed and pushed on 2026-12-31, before any model answered under them. One amendment came after the full run, to how scores are written down, not to the bar or to any answer. It is in `protocol.json`.

# The rules

## Why ask

Three papers of 2026 come close, as found on 2026-12-30 and not checked again here. One finds languages that agents invent learnable in context from a description. One finds that invented symbol systems lose accuracy when passed to another model. One finds that conventions stay brittle across communities trained apart. None judges with programs that run. A program is either right on new data or it is not, so nobody has to take a model's word for what a message meant.

## The world

Nothing in the language is a word. A meaning is one or two of ten steps done to a list of numbers: reverse, sort, double, add one, flip signs, drop the first, keep evens, keep positives, drop repeats, add up. A message is one to six of twenty marks such as `◐ ▲ ♠ ✚`. A **book** is messages beside what they do to a few lists. It never says what a message means.

- **The inventors** are gpt-oss-20b (OpenAI) and qwen3-coder-30b (Alibaba), on Amazon Bedrock. Each founds books from nothing: it is told the steps and asked for messages whose parts stand for the parts of what they do.
- **Judging.** For a book, each company writes messages for meanings the book does not have, and the other company reads them with the book and names the steps. Books read best survive.
- **Growing.** A child book is written by the other company, which saw only 12 entries of its parent. So every living book after the first round has passed through both companies, and what is hard to pick up is lost on the way.
- **The exam.** At the end each inventor writes messages for 20 meanings that nothing in the world has touched, from the last best book. Those messages are what the learners read.

## The learners

They come from companies that took no part.

| family | how it is asked | veiled | scrambled |
|---|---|---|---|
| Ministral 3 8B (Mistral), on Bedrock | ten messages a prompt | 10 | 5 |
| a Claude model (Anthropic), through `claude -p` with no tools | every message in one prompt | 4 | 2 |

- **veiled:** the last book, as the world grew it.
- **scrambled:** the same book with every message moved onto another entry's lists. The marks and the meanings are the same, joined up wrongly.
- **plain:** one call for each family, with no language at all: the 20 exam meanings as lists, to name the steps. It says whether the family can do the exercise.
- **natives:** each inventor reads the other company's exam messages with the same book. It measures what the language carries. It is not a learner.

## The bar

A learner family **has learned the language** if

1. its plain call names at least 10 of the 20 exam meanings. If not, it is **too weak to tell**,
2. veiled learners are right on at least a quarter of their answers,
3. veiled beats scrambled, by a two-sided sign-flip test over messages, p < 0.01,
4. scrambled learners are right on at most a tenth,
5. veiled right answers cover at least 5 different exam meanings.

It has learned it **as well as its makers** if, besides, its veiled share is at least the natives' share. With fewer than 10 exam messages written, nothing is tested. Anything else is **not shown**. Naming two steps at random is right about one time in a hundred.

The question is answered **yes** if every family that is not too weak to tell has learned it, **partly** if some have, **not shown** if none has, and nothing is said if both are too weak to tell.

| what happens | what it suggests |
|---|---|
| learned, as well as its makers | the language holds outside the companies that made it |
| learned, below the makers | it carries over, with loss |
| natives right, learners not | the makers share something the book does not teach |
| natives near nothing | the inventors did not grow a language they share, so there was little to learn |
| Ministral too weak to tell | as in bench/gpu and bench/nested: it says nothing either way |

## The pilot

Its own seed, two rounds, the 10 pilot meanings as its exam, two veiled and one scrambled Ministral learner, one of each Claude learner, at most 1 USD. It never touches an exam meaning, and none of its answers count. The full run is made only if:

1. the world ran all its rounds and its exam without being stopped,
2. the last book has at least 10 entries,
3. at least 80% of the calls of every model, learners included, came back with a readable answer,
4. each inventor wrote at least half its exam messages,
5. the natives were right at least once.

Learner scores are not part of that decision. If the pilot fails on 1 to 4 for a cause in the code or the limits, one amendment is allowed, written in `protocol.json` with its reason, and one more pilot. If 5 fails, or a second pilot fails, the full run is not made, and the result is that the inventors did not grow a language they share.

## Run 0

The first `world.py` ran once on 2026-12-25, before these rules, with all three Bedrock models as inventors and readers who had to carry the steps out by hand: 134 calls, 0.13 USD. Every book scored 0. gpt-oss-20b, at low effort with 4,096 tokens, wrote no message at all, and in plain English the three carried out 16, 3 and 1 of 20. Its record is `runs/0-dec25/world.json`. That is why readers now name steps that are run, gpt-oss-20b thinks at medium effort with room, and Ministral only learns.

## Calls and record

Every prompt is asked once. A failed call is asked again, at most six times, and then counts as no answer. Only credits already held are used: Bedrock through the role in `.github/workflows/first-world.yml`, at most 1 USD for the pilot and 4 for the full run, and the Claude plan this work runs on. Everything a run prints goes into `runs/<stage>/` and is never edited.

```
python3 bench/world/world.py test        # a whole stage with stand-ins that call nothing, and its grade
python3 bench/world/world.py grade       # grades every saved run again, no model
node bench/world/learn.mjs <stage>       # the Claude learners, from runs/<stage>/prompts.json
```

The stage to run is the `stage` line of `world.json`. Changing it on this branch starts the workflow.
