# One model to another in twelve bits

**Qwen reads a request, and a tock program turns its state into 12 bits. Granite, a model from another maker that gets only those bits, names the right topic for 529 of 1,500 requests. Guessing gets 10.** Run on 2026-12-30: three frozen open models, 150 topics, nobody trained.

Granite is the stranger: the search for the program never used it.

| what Granite gets | its size | requests it learned from | topics right |
|---|---|---|---|
| nothing about the request | 0 | 0 | 0.7% |
| 12 bits made for another request | 12 bits | 15,000 | 0.7% |
| one word Qwen writes | about 53 bits as text | 0 | 20.0% |
| three words Qwen writes | about 80 bits as text | 0 | 24.4% |
| **12 bits from Qwen's state** | **12 bits** | **15,000** | **35.3%** |
| the request itself | the whole text | 0 | 41.2% |

SmolLM3, whose states the search did use, gets 44.3% from the same bits and 66.9% from the request. Qwen gets 45.0% from its own bits and 65.3% from the request.

## Read these numbers with care

- **The search did not help.** A textbook method (k-means, on all 2,560 numbers of Qwen's state) gave Granite 37.1% at 12 bits, more than the evolved program's 35.3%. A search a third as long that kept changes at the same rate, without asking whether they were better, gave 35.6%. The result comes from the lookup at both ends, not from evolution.
- **One run.** With 1,500 requests a score can be off by about 2 points either way, so smaller gaps mean little.
- **Words had no lesson.** Granite learned what each message means from 15,000 other requests it read itself, without their topics. Qwen's words came with no such lesson. With 1,000 requests to learn from, the bits give Granite 12.5%, less than one word. It takes about 3,000 to match three words.
- **There is a shorter way when the list of topics is known.** Qwen could number the 150 topics and send its answer in 8 bits, right 65.3% of the time. Here the program never sees the list.
- **A fourth model was dropped before any message was made.** The rule, set in advance, was to name the topic from your own whole state at least half as often as from the request. OLMo 2 1B got 26.3% and needed 27.3%. Granite, which had passed, became the stranger.
- **12 bits was the size named in advance.** Granite did better with 8 bits, 37.9%.
- **Some settings were chosen with the topics known.** Which layer of each listener is written into, and how strongly, was picked once on 600 other requests, with another textbook method, and used for every row.
- **Most of the message goes unheard.** A table made with the true topics names the topic from the same bits 89% of the time.
- **It is one task,** short requests in English, and the table above has one sender.

## How it works

1. Qwen3 4B reads `Request: "..."` and then `Topic:`, so it is about to name the topic. Its state there is 2,560 numbers, four fifths of the way through the model.
2. [`message.tock`](message.tock) looks at 32 of them and says which of the 4,096 lists in [`program.json`](program.json) they are nearest to. That number, 0 to 4,095, is the message. The program is a lookup. What the search made is the lists and the choice of the 32.
3. The listener has a dictionary: for each message, the average of its own states on the training requests that make it. Its usual state is moved toward that average, twice the distance, and written into a blank request. It then ranks the 150 topics, less what it says to a blank request with nothing written in.

No model is changed. The search starts from groups of requests that Qwen's and SmolLM3's states have alike. It keeps a change only when the message predicts those states better, on two sets of requests it did not learn from. It never sees a topic.

## All sizes

Topics right, out of 1,500. Qwen sends, and the columns are who listens. The textbook is k-means.

| bits | evolved: Qwen | SmolLM3 | Granite | textbook: Qwen | SmolLM3 | Granite |
|---|---|---|---|---|---|---|
| 4 | 6.5% | 7.5% | 7.1% | 5.8% | 7.9% | 6.9% |
| 6 | 22.8% | 22.7% | 20.7% | 22.9% | 22.9% | 18.2% |
| 8 | 44.9% | 44.7% | 37.9% | 48.9% | 44.3% | 36.8% |
| 10 | 45.5% | 44.3% | 37.5% | 49.3% | 46.2% | 37.7% |
| 12 | 45.0% | 44.3% | 35.3% | 47.7% | 45.6% | 37.1% |

[`results.json`](results.json) has the rest: three more textbook methods, SmolLM3 and Granite as senders, every control, and how the score grows with the requests a listener learned from.

## Check it

```
node bench/mind/check.mjs        # message.tock makes 40 messages, plain code all 1,500, and each is looked up
node bench/mind/check.mjs all    # message.tock makes all 1,500, in about two minutes
```

It needs no model. [`requests.json`](requests.json) has the 32 numbers for each of the 1,500 requests, and [`heard.json`](heard.json) has what each model named for every one of the 4,096 messages. The 12 bit scores of the evolved program are counted again from those. The other rows, and that the models did name those topics, take two 16 GB graphics cards and about 6 hours 40 minutes:

```
MODELS='{"qwen":"Qwen/Qwen3-4B-Base","smol":"HuggingFaceTB/SmolLM3-3B-Base","granite":"ibm-granite/granite-3.3-2b-base"}' OUT=run python3 bench/mind/mind.py
python3 bench/mind/pack.py run    # makes the four files here from what the run wrote
```

Without `MODELS` it is the first try, with OLMo, which stops.

## What a few bits can carry

A message of 4 bits can lead to 16 different answers and no more, whatever the two models do. So with 4 bits at most 10.7% can be right here, and the best was 7.9%. [`Few.lean`](Few.lean) proves it for any sender, any listener and any number of messages in a row. From 8 bits up there are more messages than topics, and the limit says nothing about this task.

A message this small can be tried in full: `heard.json` has all 4,096.

## What others have done

Models passing states to each other is a busy field, and this is not the first message in few bits.

- [SYNC](https://arxiv.org/abs/2610.19696) sends numbers of words from a shared list. Each receiver writes them into its state with its own directions, and nothing is trained.
- [Frozen Small Language Models Pass Private Facts Better than Text](https://www.preprints.org/manuscript/202611.1279) sends exactly 150.4 bits through a trained code-book.
- [LatentCommBench](https://arxiv.org/abs/2612.03355) found that no method it tried beat text, or one model alone, on average.
- [A causal audit](https://arxiv.org/abs/2607.26773) shows why the second row of the table above is needed: a message made for another example can raise a score too.

What this adds is that every message, and what each model made of it, is here to look up.

## Sources

Requests: [CLINC150](https://github.com/clinc/oos-eval) by Larson and others, 2019, CC BY 3.0, with 15,000 to learn from, 3,000 to choose with and 1,500 to score. Models: Qwen3-4B-Base, SmolLM3-3B-Base and granite-3.3-2b-base, all Apache 2.0.
