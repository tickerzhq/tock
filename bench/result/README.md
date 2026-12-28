# Learning tock from what its own programs do

A model writes tock programs, the interpreter runs them on hidden inputs, and the model learns from which were right.
[bench/train](../train/README.md) taught a model by copying right programs, and twice as many gave no further gain. This asks whether the result teaches what copying does not.

**No. In tock, learning from results made the model worse, and more copying made it better.** In TypeScript the two came out level.

| Right, of 1,624 (406 new tasks, 4 tries each) | Untrained | After copying (the start) | Then more copying | Then learning from results |
|---|---|---|---|---|
| tock, redesigned (g1b) | not run, out of time | 233 (14.3%) | **322 (19.8%)** | 178 (11.0%) |
| TypeScript | 125 (7.7%) | 304 (18.7%) | 355 (21.9%) | 338 (20.8%) |

- **The planned test, in tock: no pass.** Results are 8.9 points behind copying (p < 0.0001) and 3.4 behind the start (p = 0.0014). To pass they had to be 3 ahead of both.
- **In TypeScript** results are 1.0 point behind copying (p = 0.51) and 2.1 ahead of the start (p = 0.11). Neither is told apart from noise.
- **More copying still helped.** 5.5 points in tock (p < 0.0001) and 3.1 in TypeScript (p = 0.0086).
- **The reward was not gamed.** Of the paid programs checked, 1 of 496 in tock and 8 of 907 in TypeScript were wrong on new inputs. Another 11 in TypeScript had no new inputs to be checked on. The limit was 5 percent.
- **The grading was corrected once, after review.** One exam task, `t8192`, had no new inputs, so answers to it had counted without that check. Now none counts. That took 2 from copying in tock, and 1, 1 and 4 from the first, second and last TypeScript scores. The verdict did not change.

One run with seed 1 on two T4s, 8.7 hours, on 2026-12-26. The rule, [result.json](result.json), was pushed before the first training step and not changed.

## Why it lost in tock

What was seen:

- **Answers grew until they were cut off.** On the exam 194 were cut off at 1,024 tokens, against 31 at the start and 22 after more copying. The mean answer went from 486 to 596 tokens. In practice cut off answers rose from none in the first rounds to more than one in ten in the last.
- **There was little to learn from.** In a round of 8 tasks, 2.7 on average had both right and wrong programs in tock, against 4.3 in TypeScript. The rest teach nothing.
- **There were few rounds.** 37 in tock and 89 in TypeScript, 4,736 and 11,392 programs. The published run this follows tried about 150,000.

What may explain it, not tested:

- **The formula lets long wrong answers off lightly.** Each answer's push is divided by its length, so a long wrong program is discouraged less per token than a short one. That is a choice in Agnostics' formula, kept here.
- **The step may be too large for so noisy a signal.** The rate is copying's.

Two things leaned against results in tock, and neither was planned:

- **Time lost to memory.** 28 of the 37 rounds ran out of GPU memory while writing and began again with half as many at once. That took about 3,600 of the 10,000 seconds (an estimate from the rounds that did not). The sampler was changed after the trial, and the short plan that ran first did not catch it.
- **Copying had fresh programs left.** Its first pass was stopped by the clock at 1,848 of 3,896 programs, so more copying in tock met many programs for the first time. In TypeScript the first pass was finished.

So this is a result about this recipe in this much time on one small model. It does not show that a model cannot learn tock from its own results.
A next try should first stop the growth in length, fix the memory, and finish the copying. That is a new protocol, not another seed of this one.

A neighbouring test, [pull request 149](https://github.com/tickerzhq/tock/pull/149), asks this of a 7B model in tock alone. There the model learns from its right programs only, and
the arms get the same number of programs. Here it learns from right and wrong ones, the arms get the same GPU time, and TypeScript is trained beside tock.

## The test

One small open model, Qwen2.5-Coder-1.5B, first copies 3,896 right programs once through. From there it goes on in two ways for the same time on the same kind of GPU:

- **copy**: it copies the same programs again, in new orders.
- **result**: it writes 16 programs for a task, they are run, and it learns from which were right.

Then each sits an exam of 406 tasks never practised, four tries at each. A program counts when it is right on every hidden input. All of it is done in tock and, apart, in TypeScript.

**It passes if, in tock, result beats copy and also beats the model it started from, each by 3 points or more with p < 0.05.** The second is there so that more copying making a model worse is no win for results.

## Ways to be paid without solving the task

`holes.mjs` tried these on the tasks before any training, and `bench/test/result.test.mjs` keeps them shut:

| Tried | Paid |
|---|---|
| Nine programs that never read the rules (one fixed answer, the shown examples by heart, the input back, its sum and so on), on all 2,551 tasks | 1 task, by the sum of its input. It is off the exam |
| Eight programs that go for the grader (a changed `JSON`, a climb out of the context, looking for the answers, never ending and so on), on 52 tasks | None |
| Right programs with one small thing broken, 7,083 | 1,374. On new inputs 79 of them are wrong, 1.1% of all |
| Programs already graded right, 3,790 | 38 are wrong on new inputs, 1.0% |

So the reward is all or nothing, and the last two rows are why an exam program must also be right on three more draws of inputs.
Paying a little for programs that run, or that are nearly right, is known to teach a model to write empty ones ([Agnostics](https://arxiv.org/abs/2508.04865), section C.3).

After a run, up to 1,000 paid programs a language are graded again, on the same inputs and on new ones where the task has any. If more than 5 percent fail, the run is void.

## Checks before the run

- The whole job ran once on four CPU cores in 16 minutes, with a 0.5B model and six tasks.
- The learning step raises what it is paid for: that model practised two easy TypeScript tasks over and over, and its right programs went from 1, 0 and 1 of 32 in the first three rounds to 13, 16 and 15 in the last three.
- Untrained, the 1.5B model wrote no right tock program in 64 tries on practice tasks, and 7 of 96 in TypeScript.
- A 14 minute trial went through every step on two T4s.

## Run it

```
node bench/result/holes.mjs                       # the ways to be paid without solving
node --test bench/test/result.test.mjs            # the reward, the split and the frozen rule
python bench/test/result_model.py                 # model.py against the Hugging Face model (needs torch and transformers)
COMMIT=<commit> OUT=/tmp/out python bench/result/kaggle_job.py    # the whole job. Without a GPU, a rehearsal in minutes
node bench/result/grade.mjs bench/result/runs-1   # grade the saved answers again in the box, about 50 minutes
```

- `prep.mjs` makes the job's data from round two of bench/train. `learn.py` copies, practises and sits the exam. `model.py` is the model, in plain PyTorch.
- `reward.mjs` grades while the model trains. The process that runs a program is given the inputs and never the right answers.
- Every prompt in a language starts with the same guide, about 3,800 tokens in tock. `model.py` reads it once for a batch, which is what makes this fit on a T4.
- `kaggle_job.py` gets the code and tasks from this repository at one commit, and Node by its hash. Each language has one of the two T4s.
  The job took 8.7 hours. Kaggle stops it at 9.
- `runs-1/` holds every exam answer, every practice program with its verdict, and the logs. The adapters are not kept here.

## What it will not show

- It is one small model. Its scores are not to be set beside the 14B model's in bench/train.
- One run a language. The p values cover the tasks, not another training run landing elsewhere.
- The exam tasks and the practice were written by the same model, so they are alike.
- The published runs this follows tried far more programs, about 150,000. This miss may be a matter of time on the GPU.
