# Offline First Contact link replay

Run from the repository root with Node 24.22.3.

```sh
node site/scripts/contact-link.mjs
node --test site/scripts/contact-link.test.mjs
```

This benchmark asks whether a corrupted copy of a learned mapping can be checked against three retained demonstrations. It does not send actions, call a service, train networks or regenerate the 128 worlds. The site and Labs runners are unchanged.

## Observations and decision rule

The input is the existing First Contact archive in site/public/lab/contact, with tasks.json followed by the 24 score files in SignalMap order. The script pins the SHA-256 of those concatenated bytes. A revision change stops replay. Review the changed observations and expected counts before deliberately starting another revision.

The existing infer function chooses a permutation using the three training directions and its usual tie rule. Pack its four digits into one byte, most significant digit first. For each accepted mapping, count only the archived held-out west and two-leg route hits for that seed. Every refusal contributes zero hits, with all attempts retained in the denominator. No held-out score enters the decoder or acceptance check.

The offline guard requires the pinned revision, a numeric byte, a legal permutation and agreement with all three distinct source demonstrations. Three distinct consistent pairs determine the fourth by elimination. Seed 66 maps two inputs to 1 and cannot pass. It already scored zero on the held-out tasks. A valid-looking replacement permutation still fails the guard. Regression tests enumerate every byte for every seed.

The guard has enough trusted local information to reconstruct the mapping without any transmission. The existing runner already does so. This measures redundant transport and auditing, with no bandwidth advantage over local inference. It cannot protect a live receiver that lacks those examples. A file digest pins the experiment and does not authenticate a peer.

## Channel costs and results

Only the corruption is simulated. Each channel repeats the same 128 archived tasks 64 times, for 8,192 frames. These repetitions are not new independent worlds. Both policies have the channel profile supplied in advance. No pilot estimation, framing or feedback is included. The calibration equivalent is 192 bytes once per archive, three pairs of two-bit symbols per seed. The runner uses those records locally and sends zero frames. The comparison uses actual packed arrays for both transport arms.

| Profile | Compact bytes | Fixed bytes | Refused in either arm | Wrong before guard | Wrong accepted |
| --- | ---: | ---: | ---: | ---: | ---: |
| Clean | 8192 | 16384 | 64 | 0 | 0 |
| Single | 12288 | 16384 | 64 | 0 | 0 |
| Burst | 12288 | 16384 | 64 | 0 | 0 |
| Independent 5% | 16384 | 16384 | 399 | 58 | 0 |

The compact policy selects a raw byte for clean, a shortened Hamming code with permuted columns for single and burst, and the fixed 16-bit octacode for independent noise. Single and burst each leave half the frames unchanged in expectation. Otherwise they flip one uniformly located bit or a uniformly located run of three within the frame. Their decoders are separate. The decoder assumes uniform bytes, sums likelihoods over all possible inputs and refuses if a wrong answer costs 25 times a refusal and its expected loss exceeds one. An impossible observation also yields a refusal.

The existing runner has 1,503,579/1,638,400 west hits and 4,292,686/4,915,200 route hits per pass. Clean, single and burst retain both totals. Independent noise yields 263,496,482/314,572,800 route hits across repeats. The decoder initially refuses 280 times. Six of its 58 incorrect outputs are valid permutations. The final 399 refusals include the conflicting seed, with overlaps counted once. These figures apply to archived mapping bytes only. They do not regrade earlier neural signals or demonstrate a reliable production protocol.
