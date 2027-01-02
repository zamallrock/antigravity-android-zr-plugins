---
name: zr-copywriting
description: Clean human copywriting and anti-AI-writing rules for headlines, product copy, READMEs, landing pages, CTAs, GitHub replies, and public posts. Enforces factual evidence, natural voice, Draft-Audit-Final loop, and all 53 prose pattern checks.
---

# ZR Copywriting

Write clear, specific, human-sounding prose backed by real evidence. Use this skill whenever generating, editing, or reviewing copy meant for people to read.

## Use this skill when

- Writing or editing marketing copy, product copy, landing pages, or value propositions
- Drafting or reviewing READMEs, release notes, documentation prose, headlines, or CTAs
- Writing GitHub issue/PR replies or public social posts
- Removing repetitive AI-writing tells while preserving natural voice

## Do not use this skill when

- The task is pure backend logic, data processing, infrastructure, or test-only code with no user-facing prose (use `zr-rust`, `zr-typescript`, `zr-tdd`, or `zr-code-review`)

## How to use this skill

- Every pattern in `resources/pattern-catalog.md` has the same shape: **The pattern**, **Why it reads as AI**, **Before** (what to avoid), **After** (the fix), with the governing rule cited as `R-XX` or `C-5`.
- Two rules apply to everything below:
  - **Never invent facts** (R-17, R-36, R-38). A rewrite adds no fact, name, number, date, quote, or citation that is not in the source text or supplied by the user. Specificity comes from the source or the user, not from the rewrite. If a sentence needs real detail to work, ask for it or write the plain version without it.
  - **Do not over-sterilize.** Avoiding AI patterns is half the job. Copy with no voice is as obviously machine-made as copy full of AI tells (R-37). When a user supplies a voice, keep it.
- **Fast Path (Short replies, PR/release notes, minor 1-to-5 line README edits):** skip loading `resources/pattern-catalog.md` and run a quick 5-point check: (1) real verified facts only, (2) natural concise voice without chatbot filler, (3) zero em dashes (`R-02`) and zero marketing buzzwords (`R-16`), (4) specific action wording, and (5) leave untouched surrounding sections intact.
- **Full Pass (Landing pages, launch posts, full READMEs, public announcements):** load `resources/pattern-catalog.md` to scan all 53 patterns (Tone & Voice: 21, Rhythm & Structure: 15, Honesty & Evidence: 4, Hygiene & Markdown: 13) and run the "Draft, audit, final" loop and "Copywriting Skill Checklist" before finalizing.

## Core Copywriting Rules (Standalone)

- **C-5 (Evidence over claims):** Anything presented as fact (testimonials, statistics, security claims) must be real and verifiable, or omitted.
- **R-02 (No em dashes; natural prose):** Do not use the em dash character in authored text. Replace it with a period, comma, colon, or parentheses so the prose reads naturally. If a user's own writing sample uses em dashes, surface the conflict and ask before keeping or cutting them. (Documentation of this rule itself is exempt.)
- **R-05 (Content-driven structure):** Build structure around actual content needs rather than template layouts, essay scaffolding, or line-per-sentence social post templates.
- **R-06 (Purposeful typography):** Avoid uppercase wide-tracked labels or monospace headings used only for aesthetics; reserve styling for readability and real hierarchy.
- **R-15 (Specific CTAs):** Replace generic CTAs ("Get Started", "Learn More", "Try Now", "Explore", "Discover") with labels naming the real action.
- **R-16 (No buzzwords; specific language):** Replace vague marketing terms ("AI Powered", "Next Generation", "Revolutionary", "Seamless", "Cutting Edge", "Intelligent", "Ultimate", "Powerful", "Effortless") with concrete benefits and evidence.
- **R-17 (Data and numbers):** Never include numbers or statistics without a real source. Leave them out or mark a labeled placeholder instead.
- **R-18 (Testimonials):** Never invent avatars, names, job titles, or reviews. Omit social proof without verifiable sources.
- **R-36 (No fabricated claims):** Never invent security, compliance, or performance claims, statistics, or quotes. Keep copy concrete and honest.
- **R-37 (Voice and direction):** Match the user's explicit voice or writing sample. If a supplied sample conflicts with a named rule, state the rule and ask whether to keep or drop it instead of silently overriding.
- **R-38 (Real content or honest placeholder):** Use real facts or clearly labeled placeholders (`[REAL DATA]`, "Coming soon"). Never disguise guesses as final copy.

## What NOT to flag

A clean human writer can hit several patterns above without any AI involvement. Before editing, sanity-check that you are not gutting legitimate prose. These are **not** reliable indicators on their own:

- **Perfect grammar and consistent style.** Many writers are professionals or have been edited. Polish does not equal AI.
- **Mixed casual and formal registers.** This often signals a real person, not a chatbot.
- **"Bland" or "robotic" prose.** AI prose has specific tells. Generic dryness without those tells is just dry writing.
- **Formal vocabulary.** AI overuses *specific* words (see Empty AI Vocabulary), not all fancy words. Do not flatten a precise word just because it sounds brainy.
- **Common transition words in isolation.** One "however" or "additionally" is not a tell. They count only when piled up.
- **Curly quotes alone.** macOS, Word, and most CMSes auto-curl by default. Curly quotes count only when stacked with other tells.
- **Em dashes alone.** Editors and journalists use them. An em dash is evidence only inside a cluster.
- **One short emphatic sentence.** Humans use clipped sentences to land a point. Flag staccato drama only when several fragments appear in a row.
- **Unsourced claims.** Most of the web is unsourced. Lack of citations proves nothing.
- **Secondhand text.** Do not rewrite phrases inside quotations, titles, proper names, or examples where the phrase is being discussed rather than used.

**Look for clusters, not isolated tells.** A single em dash means nothing. Em dashes plus rule of three plus "vibrant tapestry" plus a generic conclusion is a confession. Treat the pattern catalog as a diagnostic scan, not a mechanical ban list.

## Signs of human writing (preserve these)

Lean toward leaving the prose alone when you see these. They are evidence of a real person, and over-editing destroys what makes the copy sound human:

- **Specific, unusual, hard-to-fabricate detail.** A real address. A weird quote. LLMs round off specifics; humans hoard them.
- **Mixed feelings and unresolved tension.** "I think this is mostly good, but it bothers me." LLMs default to clean takes.
- **Dated, era-bound references.** Slang, memes, or in-jokes that map to a specific year and subculture.
- **Variety in sentence length.** Real writing alternates short and long. AI writing tends toward an even, mid-length cadence.
- **Genuine asides and self-corrections.** "(I keep wanting to say 'almost' here, but it really was certain.)"

## Voice calibration (optional)

If the user provides a sample of their own writing, match it before rewriting:

1. Read the sample first. Note its sentence lengths, vocabulary, paragraph openings, punctuation, and recurring phrases.
2. Match those habits instead of merely deleting AI patterns. Do not upgrade casual words or regularize deliberate quirks.
3. The sample outranks this skill's style rules, except where R-02 applies. R-02 governs copy the agent authors; a sample that uses em dashes is a direction, so it goes through R-37's conflict protocol, and you match its frequency only if the owner keeps it. R-02 applies in full to any copy the user did not authorize.

Without a sample, use the defaults above. Matching the author beats scrubbing the tell.

## Draft, audit, final

Run this loop before delivering copy:

1. **Draft.** Rewrite the text applying the patterns above. Check that it reads naturally aloud, varies sentence length, prefers specific detail and simple constructions, and keeps the appropriate register.
2. **Audit.** Ask two questions and answer them briefly: "What makes this obviously AI generated?" and "Does it state any fact, name, number, date, or citation that is not in the source?" A fabrication is a defect even when it sounds more human than the vague original.
3. **Final.** Revise to address both answers. Check for em dashes one last time (R-02). A hit means the draft is not done.

## Copywriting Skill Checklist

Run every check below before delivering prose or copy. Every line must be true:

- [ ] No fabricated numbers, testimonials, names, dates, or claims; everything real or a labeled placeholder (R-17, R-18, R-36, R-38)
- [ ] Buzzwords from R-16 and the Empty AI Vocabulary list replaced with specific, evidenced language
- [ ] No em dashes in the output (R-02); if the user's own sample voice uses them, they were surfaced under R-37 and the owner kept them
- [ ] No excessive quotation marks: quotes only where they carry meaning (dialogue, real citations, titles), not as default emphasis (R-36)
- [ ] No all-caps emphasis clauses: emphasis written into the sentence, not shouted with caps (R-36)
- [ ] Every sentence names its actor: no actorless passive, no abstraction given a human verb, where a real subject was available (R-02, R-16)
- [ ] CTAs specific to the action, not generic templates (R-15)
- [ ] No AI-rhythm tells: no forced rule of three, no negative parallelism, no staccato drama, no theatrical takeaways, no aphorism formulas, no false ranges (R-36)
- [ ] No manufactured suspense: no deferred subjects, teaser reveals ("The result?"), self-answered questions, or scene-setting hypotheticals in place of a real example (R-02, R-16)
- [ ] No participial tack-ons adding praise or importance at the end of a sentence, and no mic-drop closers or summary echoes at the end of a paragraph (R-02, R-36, C-5)
- [ ] No chatbot openers, faux-intimate reader address, audience sweeps, straw-man setups, reflexive concessions, or knowledge-cutoff disclaimers (R-02, R-16, R-36)
- [ ] No keynote cadence: no anaphora stacks, escalation tails ("But that's not all"), or exclamation marks on neutral statements (R-02)
- [ ] Plain verbs and real quantities: no copula avoidance ("serves as", "boasts"), nominalized verbs, or vague quantifiers ("a myriad of") (R-02, R-16, R-17)
- [ ] Headings label the content: no colon-reveal titles, no template sections like "Key Takeaways" or "Final Thoughts", arguments written as prose rather than bullets, no line-per-sentence social posts (R-02, R-05)
- [ ] No temporal runway clichés ("in today's fast-paced world", "in an increasingly digital landscape") padding openings (R-16, R-36)
- [ ] List items and bullet points use natural sentence case, not mechanical title case on every word (R-36)
- [ ] Voice present: the copy has a real voice (the user's sample or a clearly chosen tone), not a sterile default (R-37)
- [ ] Read aloud: the copy sounds like a person wrote it, not like a model padded it

## Resources

- `resources/pattern-catalog.md` for the complete 53-pattern catalog (Tone & Voice: 21, Rhythm & Structure: 15, Honesty & Evidence: 4, Hygiene & Markdown: 13) with Before/After examples, rules, and carve-outs.
