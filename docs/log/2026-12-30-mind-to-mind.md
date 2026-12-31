# 2026-12-30: one model to another in twelve bits

Sami asked for agents that read minds, with proof.

- `bench/mind`: Qwen3 4B reads a request, `message.tock` turns its state into 12 bits, and Granite, which the search never looked at, names the
  topic from the bits. The page has the numbers and what is wrong with them. Two of Kaggle's free graphics cards, no cost.
- **The evolution did not help.** k-means on the whole state is as good or better at most sizes, and so is changing the program without the check.
- **The first run stopped itself.** OLMo 2 1B missed the rule set beforehand (hear your own state at least half as well as you read), before any
  message was made. It was left out, and the rule was kept.
- `check.mjs` counts the 12 bit scores again with no model. `mind.test.mjs` ties the page's tables to the data.
- `Few.lean` proves how much k bits can carry, for any two models.

Next: a sender that says more than a topic, a listener that needs fewer than 15,000 requests to learn the language, and words given the same
lesson, so that the comparison with text is even.
