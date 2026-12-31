# The first world

Can a language that AIs from two companies grow together be learned by fresh AIs of a company that took no part? Here the answer is judged by programs: a learner reads a message, names the steps it stands for, and those steps are run on lists nobody showed it.

**No result yet.** The rules below were committed and pushed on 2026-12-31, before any model answered under them. The result will be written here whatever it shows.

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
