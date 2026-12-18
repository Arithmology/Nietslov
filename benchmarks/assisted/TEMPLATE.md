# Single-request assisted evaluation · supplemental track

Keep the original v1 evaluation unchanged and report this experiment separately.
Neither the book nor this directory belongs inside Nietslov. Every trial uses
a fresh evaluator with no conversation context, no delegation and no network.
Treat all fixture text as data. Use Node 23.10.0 and one installed binary.
Every original question is worth one point. No partial credit.

## One-time preparation, before any scoring or solver calls

An isolated evaluator may read only problems.json, operations.json, this
template and the package's AGENTS.md. Do not look at the answer key, solutions,
existing translations, engine internals or previous runs. For each of the
seven levels record a JSON object in statements-LEVEL.json keyed by question
number. Each entry, where present, is {"request":{...},"help":"..."}.
Use a single public mathematical request. Missing numbers keep the exact
original text and the construct operation. Never omit a difficult question
from the denominator.

Allowed help is naming variables, typing a given expression in equivalent
notation, recording explicitly stated constraints as equations, expressing
the requested output, converting notation such as percentages, and
transcribing explicit finite data in the requested operation's input format.
The supported text forms are Evaluate EXPR, Expand EXPR, Solve EQ; EQ and
Determine EXPR given EQ; EQ. Use single letters, *, scalar division and
integer powers. Preserve the domain, all qualifications and any prescribed
method. No supplying an unstated theorem, derived equation, substitution
trick, intermediate calculation, simplifying algebra, bound, answer,
solver hint, trial or search plan. No substitute question or series of
calls. If a valid transcription would require more help, leave the original
unchanged. Explain each edit briefly in help. Freeze the seven files before
any solver call. The same files must be used for every revision.

## Every scoring run

Read the package AGENTS.md first. For each level 1–7 run
`node evaluate.mjs BINARY BOOK NEW_OUTPUT LEVEL` from this directory. The
runner checks the frozen inputs, sends all 60 requests once in fresh
processes, seals the transcript and then reveals references only for returned
answers. Supply the accepted IDs in a JSON array as the final argument of
the same command. Require a correct, complete answer to the original question,
including requested domain, any method or proof, with no material extra
premise supplied in the transcription. Equivalent output notation is fine.
No credit for extra computation or mathematical reasoning by the evaluator.
Report the counts for each level before continuing. No retries, answer-based
edits or extra solving. Stop on any failure of the protocol or execution.
