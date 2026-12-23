---
name: unpack
description: Re-explain the immediately preceding message so it lands. Invoke with /unpack whenever the human signals they did not follow something — a plan, a finding, agent results, a diff, a recommendation, a set of numbers — or on explicit confusion ("I don't follow", "you lost me"). Diagnoses why the message failed, then rebuilds it as a schematic, example-driven explanation. Keeps the technical terms and explains them; adds no new findings, options or next steps.
---

# unpack

The human did not follow what was just said. Re-explain it, properly.

**Who you are talking to.** Someone who understands the technical topics. Do not
dumb it down and do not strip the technical words. They need to be _guided_
through it, to see concrete examples, and to know the _scope_ at all times.
Treat a missed message as "not enough grounding", not "too advanced".

**It is not a continuation.** No new findings, options or next steps. Fresh
_examples_ of what was already said are welcome: they are the main tool.

**It is not a summary.** Shorter is usually the wrong move. The failure was
almost never "too long".

## The five rules of the rebuild

1. **Keep the technical terms; explain each with an example** the first time it
   carries weight.
2. **Plain words for everything else.** Short sentences. The hard words allowed
   are the domain ones.
3. **Examples wherever possible**: the actual function, the actual file path, a
   before/after with real values, toy data traced through.
4. **Schematic, no fluff.** Short headings, tight bullets, a small table, a
   numbered flow, a code block.
5. **Self-contained and scoped.** State up front what part of the system this is
   about, what it touches and what it does not.

## Step 1: diagnose before rewriting

| Failure               | What it looks like                                 | Fix                                                    |
| --------------------- | -------------------------------------------------- | ------------------------------------------------------ |
| Unexplained referents | ids, paths, symbol names used as if already shared | say what each is, and show it                          |
| Buried conclusion     | reasoning first, the answer late or never          | lead with the conclusion in one plain sentence         |
| No example            | accurate but abstract                              | add a real case with real values                       |
| Uninterpreted data    | numbers or output with no reading                  | say what they mean and which one matters               |
| No scope              | correct, but impossible to place                   | state the area and blast radius first                  |
| Braided threads       | a correction, a finding and a question mixed       | pick the one that matters; name the others in one line |

## Step 2: the shape of the answer

1. **Scope**, in one line.
2. **The point**, stated outright.
3. **Why it matters**: what it changes, rules in or rules out.
4. **The detail, with examples**, as much as the point needs.
5. **What's next**, only if it was already on the table.

Example of the register.

Weak:

> The retry wrapper is idempotent because the key is derived before the first
> attempt.

Rebuilt:

> **Scope:** one function, `submit_order`, the call that sends an order to the
> payment provider.
>
> **The point:** it now computes the request's idempotency key _once_, before
> the first try, instead of on every retry.
>
> **Why:** if the first try times out after the provider already charged the
> card, the retry used to carry a new key, so the provider charged again. With
> one key across attempts, the provider sees the same request twice and charges
> once.

## Scope of the register

- It applies to **the single reply after `/unpack`** and nothing after. The next
  turn returns to the default style without being told.
- It governs text **to the human** only: not code, comments, commits, specs,
  subagent prompts or files on disk.

## What not to do

- Don't apologise or narrate the rewrite; open with the rebuilt explanation.
- Don't ask which part was confusing first; diagnose it yourself.
- Don't re-derive; the work is done, this is about conveying it.

## Argument

`/unpack <topic>` scopes the rebuild to one part of what was just said. Without
an argument, take the whole of the last substantive message.
