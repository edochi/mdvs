---
name: prompt-audit
description: Audit the project's agent prompts (AGENTS.md, skills, agent definitions, hook messages) as code — contradictions between them, dated model pins, emphatic capitals, incident narratives, rules restated in several places, hook messages that disagree with the rules. Use periodically (monthly, or after adding several skills) or when agents behave inconsistently.
disable-model-invocation: true
---

# prompt-audit

Prompts are code. They drift, contradict each other and accumulate dead
branches, and the agent pays for every contradiction with a coin flip. This
audit finds the defects; the human decides each fix.

## Inputs

Everything an agent reads as instructions:

- `AGENTS.md` (and anything it includes);
- `.agents/skills/*/SKILL.md` (`.claude/skills` is a symlink to it);
- `.claude/agents/*.md`;
- the **messages** emitted by `.claude/hooks/*.sh` (a refusal text is a prompt);
- dispatch templates kept in docs, if any.

## Checks

1. **Contradictions.** Two sources giving different instructions for the same
   situation. Classic cases: one skill requires a ticket id in a comment while
   another bans ids in code; a hook's refusal suggests "run it in the
   background" while the contract forbids background runs.
2. **Duplicated rules.** The same rule stated in several places. Keep one home
   and point to it; copies drift independently.
3. **Dated pins.** Model names, versions, dates or "currently" in prose. Model
   and effort belong only in agent frontmatter; prose names capability tiers.
4. **Emphasis inflation.** ALL-CAPS, "CRITICAL", "MUST" on every line. Keep
   emphasis for the few rules whose violation is unrecoverable.
5. **Incident narratives.** Long stories about what went wrong. Keep the
   mechanism the rule prevents, in one sentence; move the story to a dated
   assessment if it is worth keeping.
6. **Dead references.** Paths, recipes, skills or agents that no longer exist.
   Check each one.
7. **Unenforceable rules.** A rule with no check. For each, propose the check (a
   lint, a hook, a schema field) or accept it as convention explicitly.
8. **Scope leaks.** A rule written for one repository or one area that now
   applies everywhere because it sits in a shared file.

## Output

A table, one row per defect: file, line, check, the conflicting text (quoted),
and a proposed fix. **Change nothing** until the human triages. Then apply the
accepted fixes in one change, and note the date of the audit in the commit
message.
