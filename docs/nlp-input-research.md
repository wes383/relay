# Natural-language task input — research and recommendation

- Status: implemented (2026-12-26) — offline zh/en parser in `src/logic/nlp_input/` and quick-add overlay; see `docs/PROGRESS.md` hardening slice 19 and `docs/DEVIATIONS.md` for heuristic boundaries
- Scope: typed natural-language capture in Relay Desktop (Rust 2024 + Iced 0.14, Windows personal todo app)

## 1. Question

Can a typed line such as `明天下午3点交周报 p1 #工作` or `every Friday 4pm weekly review` be
recognised into Relay's task fields (title, due date, due time, priority, list, recurrence),
and which implementation strategy fits this codebase?

## 2. What Relay can express today

Any recogniser must target the existing data model, not a generic calendar model:

| Field | Model | Notes |
| --- | --- | --- |
| Title | `Task.title`, `MAX_TASK_TITLE_CHARS = 50` | Single-line input in the create/edit dialog. Recognised spans are removed from the title. |
| Description | `Task.description`, max 200 chars | Multi-line editor; not parsed in v1. |
| List | `ListMeta { id, name, icon }` | `#` tokens resolve against existing lists only (case-insensitive, longest match). No auto-create in v1. |
| Due date | `due_date: Option<String>` (`YYYY-MM-DD` local date key) | `parse_date_key` accepts strict ISO keys only today; the picker is the only current entry. |
| Due time | `due_time: Option<String>` (`HH:MM`, 24h) | Display follows `settings.time_format` (12h/24h) and locale. There are no reminders or notifications. |
| Priority | `TaskPriority::P1..P4` | Default P4; P1 is highest (same direction as Todoist's `p1`). |
| Recurrence | `RecurrenceRule { freq: Daily/Weekly/Monthly/Yearly, interval, weekdays (0=Sun..6=Sat), anchor_day, end_date, max_occurrences }` | Presets: None/Daily/Workdays/Weekly/Monthly/Yearly/Custom. Recurrence has no time-of-day of its own; `due_date` anchors the first occurrence. End conditions use `with_recurrence_stop` / `with_recurrence_anchor` in `src/logic/recurrence/`. |

Not present in the model, so explicitly out of scope: reminders, tags/labels, durations,
assignees, multiple lists per task, natural-language subtask splitting.

### Entry points and product constraints

- Create dialog is opened by the `c` shortcut, sidebar **New Task**, list/group add buttons, and
  calendar day add; the title input is auto-focused (`open_create_task_dialog`). There is no
  inline quick-add bar today.
- UI copy must come from `src/strings/` in both zh and en.
- Resolution must respect `settings.locale`, `settings.week_start`, `settings.time_format`
  and `settings.date_format`.
- Engineering rules from `AGENTS.md`: business logic is pure Rust with `#[test]` under
  `src/logic/`; `view()` only reads state; every `src/**/*.rs` file stays <= 300 lines.
- Chinese input goes through the OS IME. `src/logic/ime.rs` already guards pre-edit state for
  Esc; any live parsing must be derived-only and must never rewrite the title field while
  composing.
- The app is offline and currently has no HTTP/TLS dependency; settings and data are plain
  JSON in `%APPDATA%\Relay\state.json` (`UserSettings` currently holds locale, theme,
  date/time format and week start only).

## 3. How established products handle this

- **Todoist typed Quick Add** is a parser: dates/times/repeats, `p1`–`p3` priority, `#project`
  and `@label` are typed directly into the task line. (Todoist's newer **Ramble** voice feature
  uses LLMs for free-form spoken capture, a different input problem.)
- **TaskPocket** describes its typed capture as "a grammar, not a model": on-device date
  extraction plus a purpose-built recurrence grammar with a shared phrase corpus run on every
  build. Its stated reasons: determinism, privacy, testability and no per-parse cost.
- **Takeaway:** deterministic parsing is the industry norm for *typed* single-line capture.
  LLMs add value for unfiltered speech/notes, not for a 50-character task title.

## 4. Candidate approaches evaluated

| Option | Coverage for Relay | Maturity / fit | Verdict |
| --- | --- | --- | --- |
| **A. In-house deterministic grammar** (pure Rust, existing `chrono` only) | Designed for Relay's exact fields and limits; zh + en authored together | No new dependencies, no network, microsecond cost, fully deterministic, easy to test and keep under the 300-line rule | **Recommended core** |
| **B. `chrono-node-rs` 0.1.0** for date/time spans | Strong zh/en date+time extraction (spike below); no recurrence, no priority/list | First published 2026-11-10, 25 downloads at review; behaviour-matched port of chrono-node v2.10.3 (16 locales including `zh.hans`/`zh.hant`); deps `fancy-regex` + `serde_json`; ~23.8k LoC; JS `Date` semantics (system time zone is always UTC, implicit noon for date-only) needs an adapter | Useful reference/corpus; optional behind an adapter later, not a core dependency now |
| **C. `dateoxide-core` 0.7.1** | Claims 205 locales; in practice weak on Chinese task phrases (spike below); no recurrence/priority/list | First published 2026-11-26 with 9 versions in 2 days, 42 downloads; deps `chrono-tz`, `postcard`, `regex`, `rustc-hash`, optional `rayon`; 12k LoC; embedded locale database | Reject for now |
| **D. `chinese-rrule` 0.1.0** | Good Chinese recurrence and relative-date grammar (`每天/每周三/工作日/隔天/每月1号…`) → RRULE + next timestamp; gaps on `今晚8点`, `12月31日`; one-shot defaults to 09:00 with confidence 0.5 | Published 2026-11-02, 13 downloads; 892 LoC single file, `chrono` only, MIT | Too narrow to adopt whole; excellent reference for zh patterns and test phrases |
| **E. Cloud LLM** (OpenAI-compatible, DeepSeek, …) | Best on free-form sentences and implicit meaning | Adds HTTP/TLS dependency, API key/cost/latency (0.5–3 s), sends personal task text off-device, non-deterministic output that still needs validation | Optional opt-in fallback only, never the default path |
| **F. Local LLM** (llama.cpp/Ollama, Qwen3-0.6B Q4 ≈0.35–0.43 GB weights, ~0.76 GB RAM, roughly 5–20 tok/s on modest 4-thread CPUs) | Handles open-ended phrasing | Ships or requires a 350 MB+ model, adds C++/GGUF inference integration or an external daemon, higher RAM/latency, still non-deterministic | Not justified for a 50-char title field |

Other crates checked and rejected: `chrono-english` (English only; 0.1.x flagged unmaintained
by RUSTSEC-2024-0395, 0.2.1 republished 2026-08-26), `natural-date` (English/German only),
`osmanthus` (GPL-3.0-or-later, incompatible with this MIT project), plus several English-only
or abandoned parsers.

### Spike evidence (2026-12-25, scratch crate outside the repo, release build)

Reference date: Friday 2026-12-25, 10:00 local. `chrono-node-rs` used `zh.hans.casual` /
`en.casual` with the reference expressed as UTC to stand in for local wall time;
`dateoxide-core` used `search_dates_full` with `languages = ["zh", "en"]` and
`relative_base = 2026-12-25 10:00`.

| Input | chrono-node-rs | dateoxide-core | chinese-rrule |
| --- | --- | --- | --- |
| 明天下午3点交周报 | `明天下午3点` → 12-26 15:00 | none | one-shot → 12-26 15:00 |
| 下周一上午10点开会 | `下周一上午10点` → 12-28 10:00 | none | one-shot → 12-28 10:00 |
| 每周三下午3点站会 | `周三下午3点` → 12-23 15:00 (past Wed; drops 每) | none | `FREQ=WEEKLY;BYDAY=WE;BYHOUR=15` |
| 每月1号还信用卡 | none | none | `FREQ=MONTHLY;BYMONTHDAY=1` (conf 0.5) |
| 今晚8点健身 | `今晚8点` → 12-25 20:00 | none | none |
| 3天后取快递 | `3天后` → 12-28 12:00 (implicit noon) | `3天后` → 12-28 10:00 | one-shot 12-28 09:00 (conf 0.5) |
| 12月31日交年终总结 | `12月31日` → 12-31 12:00 | `12月31日` → 12-31 00:00 | none |
| 周五下班前发邮件 | `周五` → 12-25 12:00 | none | one-shot (conf 0.5; drops 下班前) |
| 每周一三五跑步 | `周一` only (drops 每周/一三五) | none | `BYDAY=MO` only (conf 0.5) |
| tomorrow at 5pm call mom | `tomorrow at 5pm` → 12-26 17:00 | recognised → 12-26 17:00 | n/a |
| next friday 2pm submit report | `next friday 2pm` → 2027-01-01 14:00 | recognised | n/a |
| every monday at 9am standup | `monday at 9am` → 12-21 09:00 (past; drops every) | `monday at 9am` → 12-21 09:00 | n/a |
| every other Tuesday | `Tuesday` only | none | n/a |
| p1 buy milk #Work | none | none | n/a |

Steady-state parse cost measured on 3,800 repeated parses:

- `chrono-node-rs`: ~156 µs/parse (first batch also paid ~90 ms one-time configuration setup)
- `dateoxide-core`: ~13 µs/search
- `chinese-rrule`: ~23 µs/parse

Interpretation:

1. None of the crates solves the product problem alone. All three miss or misread recurrence
   (`每…`, `every …`), and none understands priority or list tokens. A task-level grammar is
   required either way.
2. `chrono-node-rs` is genuinely good at zh/en one-shot date+time extraction and exposes span
   text plus certainty of hour (`ParsingComponents::is_certain`), so it is a credible *optional*
   date engine if our grammar needs broader absolute-date coverage. Its recency, single
   first release, UTC/JS quirks and `fancy-regex` dependency argue against making it the
   foundation of the first release.
3. `dateoxide-core`'s advertised Chinese support did not hold up for task-style sentences
   (only 2 of 11 zh phrases matched). Reject.
4. `chinese-rrule` shows that a small rule engine can cover Chinese recurrence quickly, but
   its gaps (`今晚8点`, absolute dates, `每周一三五` weekday lists) and 09:00 defaulting mean
   we should borrow patterns, not the crate.

## 5. Recommendation

**Build an offline, deterministic, bilingual grammar in `src/logic/` as the core recogniser
(Option A), integrated into the existing create-task dialog title input with a live preview.
Keep LLM extraction out of v1; if ever added, it is an explicit opt-in button in a later
phase, not the default path.**

Why this shape:

- **Fits the model:** Relay only needs six bounded fields, a 50-character title, and
  recurrence rules that differ from RRULE (`weekdays` as 0..6, `anchor_day`, stop conditions).
  A closed-domain grammar matches the real target instead of forcing a generic calendar
  parser through an adapter.
- **Fits the architecture:** pure `parse_task_input` function under `src/logic/`, fully
  covered by unit tests with a fixed `today`; no new crates, no network, no secrets, no
  settings schema change.
- **Fast and predictable:** parsing runs on each title edit (microseconds), produces stable
  output for the same text and date, and never sends task text off the machine.
- **Constrained blast radius:** every recognised span is explicit; anything unmatched stays in
  the title, so the user never loses text.

### 5.1 Proposed interaction (v1)

In the **create** task dialog, while typing in the title field, show a quiet preview row under
the title input (using existing theme tokens and `describe_recurrence` / date-time
formatters for labels):

```text
Title   [ 明天下午3点交周报 p1 #工作                         ]
        [ 📅 明天 15:00 ] [ P1 ] [ 工作 ] [ ↻ 不重复 ]
        Recognised from your text · fields stay editable below
```

Rules:

1. **Derived preview only.** `on_task_dialog_title_changed` recomputes
   `parse_task_input(title, context)` and stores the result on `TaskDialogState`; the title
   text is never rewritten while typing and never touched during IME pre-edit.
2. **Precedence on submit:** value explicitly changed by the user in the dialog > value
   recognised from the title > dialog seed default (e.g. Today view seeding today's date or a
   group's default priority). Recognised values update the visible picker fields live so the
   preview and controls never disagree.
3. **Cleaned title on submit:** remove recognised spans, collapse leftover whitespace,
   clamp to 50 chars. If stripping would leave an empty title, keep the original text as the
   title and drop the parsed fields rather than surfacing a confusing error.
4. **Edit mode:** do not auto-parse existing titles (a title like "明天开会" may legitimately
   contain date words). Parsing is create-only in v1; an explicit "re-recognise" action can be
   considered later.
5. **Conservative matching:** only closed-grammar patterns at token/word boundaries match.
   Anything ambiguous (for example `may` without a day, bare `周`, a `#` name that matches no
   list) stays in the title. There is no "force" parse.

### 5.2 Grammar scope for v1

| Field | Chinese examples | English examples |
| --- | --- | --- |
| One-shot date | 今天、明天、后天、大后天、今晚、明早；周五/星期五、本周五、下周一、下周五；3天后、两周后；12月31日、2027-01-05；月底（optional v1.1） | today, tonight, tomorrow; Friday, this Friday, next Monday; in 3 days, in 2 weeks; Dec 31, December 31, 2026-01-05 |
| Time | 下午3点、晚上8点半、早上8点20、中午、凌晨1点、15:30 | 3pm, 3:30 pm, 15:30, 8am, noon, midnight |
| Recurrence | 每天/每日、工作日/每个工作日、每周、每周一、每周一三五、每两周、每隔3天、每月、每月1号、每年 | every day/daily, weekdays/every weekday, every Monday, every Mon/Wed/Fri, every week, every 2 weeks/every other week, every month/monthly, every year/yearly |
| Stop condition (v1.1) | 截止12月31日、共5次 | until Dec 31, 5 times |
| Priority | `p1`–`p4`（独立 token） | `p1`–`p4` |
| List | `#工作`（匹配已有列表名） | `#Work` |

Resolution rules to lock down with tests:

- Weekday names resolve to the next occurrence on or after today; `下周X` / `next X` resolves
  inside the next calendar week, using `settings.week_start`.
- `每周X` sets `RecurrenceRule::Weekly` with `weekdays = [X]` and anchors `due_date` to the
  next matching weekday (relay stores the first occurrence in `due_date`).
- `每月N号` sets Monthly plus a due date on the next N-th; `anchor_day` is filled by the
  existing `with_recurrence_anchor` submit path.
- Recurrence tokens never produce a due time by themselves; `due_time` comes only from an
  explicit time phrase (unlike `chinese-rrule`'s 09:00 default).
- A bare time (`下午3点`) without a date: apply to today, or tomorrow if that time has already
  passed at the current local clock (`Clock` is already injectable for tests). An explicit
  date is never rolled forward.
- `#` list tokens match existing list names case-insensitively, longest match first; no list
  creation, no error on miss (token stays as text).
- Repeated/conflicting matches: first (leftmost) wins within a field; a later conflicting
  token stays in the title.

### 5.3 Worked examples (today = Friday 2026-12-25, week starts Monday)

| Typed input | Clean title | due_date | due_time | priority | list | recurrence |
| --- | --- | --- | --- | --- | --- | --- |
| `明天下午3点交周报 p1 #工作` | 交周报 | 2026-12-26 | 15:00 | P1 | 工作 | none |
| `下周一上午10点开会 #工作` | 开会 | 2026-12-28 | 10:00 | — | 工作 | none |
| `每周三下午3点站会` | 站会 | 2026-12-30 | 15:00 | — | — | weekly, weekdays [3] |
| `每月1号还信用卡` | 还信用卡 | 2027-01-01 | — | — | — | monthly |
| `tomorrow 3pm submit report p2 #Work` | submit report | 2026-12-26 | 15:00 | P2 | Work | none |
| `every friday 4pm weekly review` | weekly review | 2027-01-01 | 16:00 | — | — | weekly, weekdays [5] |

### 5.4 Module layout (respecting the 300-line limit)

Pure logic, no Iced types:

```text
src/logic/nlp_input/
  mod.rs           public entry: parse_task_input(input, &ParseContext) -> ParsedTaskInput
  types.rs         ParsedTaskInput, ParsedSpan { byte_range, kind }, ParseContext, ParsedRecurrence
  scan.rs          span scanner: boundaries (ASCII word / CJK), candidate extraction, masking
  tokens.rs        p1-p4 and #list tokens
  date.rs          zh/en one-shot date phrases -> date_key
  time.rs          clock and time-of-day phrases -> HH:MM (+ period words)
  recurrence.rs    recurrence phrases + weekday lists -> ParsedRecurrence
  cleanup.rs       remove spans, collapse whitespace, clamp, empty-title fallback

src/logic/tests/nlp_input/
  zh_dates.rs, en_dates.rs, time.rs, recurrence.rs, tokens.rs, cleanup.rs, corpus.rs
```

`ParseContext` carries `today`, `now_minutes_since_midnight` (or local time), `locale`,
`week_start`, and `lists: &[ListMeta]`; output has no side effects and derives from those
inputs only.

App/UI wiring (after parser sign-off):

- `TaskDialogState` gains a derived `smart_input: ParsedTaskInput` plus per-field
  `touched_by_user` flags; `on_task_dialog_title_changed` recomputes it.
- Submit path (`app/task_dialog/submit.rs`) merges fields with the precedence rule above and
  uses `clean_title`.
- `ui/workspace/task_dialogs.rs` adds the preview chip row below the title input; new strings
  in `src/strings/{zh,en}` for the hint and chip labels; no new icons needed beyond existing
  set (list/calendar/repeat/flag icons already exist).
- No settings change in v1; no storage schema change.

### 5.5 Test plan

- Pure corpus tests with fixed `today = 2026-12-25`: every grammar row above plus
  weekday/week-start variants (Sunday/Monday/Saturday), month-end/leap dates, 12h/24h inputs,
  half-hours and `中午/凌晨` period boundaries.
- Negative tests for false positives: `may`, `周`, `p1x`, `#unknown`, `3点` inside ordinary
  words, Chinese text with no spaces, emoji/punctuation around tokens.
- Cleanup tests: span removal preserving inner punctuation, whitespace collapse, 50-char
  clamp, empty-after-strip fallback to original title.
- Recurrence mapping tests: each parsed recurrence passes `rule_for_preset` /
  `with_recurrence_anchor` / `with_recurrence_stop` validation.
- App-level tests via `BootConfig` (`persist: false`) for precedence (manual picker edit wins
  over parsed value), create vs edit mode, and submit output.
- Optional: a small phrase table adapted from `chrono-node-rs` / `chinese-rrule` examples as
  regression inputs (MIT licensed; tests only, no code copied).

### 5.6 Delivery slices

1. **Slice 1 — parser core:** `src/logic/nlp_input/*` + tests, no UI. Includes v1 grammar
   (date, time, recurrence, priority, list), span scanner and cleanup.
2. **Slice 2 — dialog integration:** `TaskDialogState` derived parse, precedence/touched
   flags, submit merge, preview chips UI, zh/en strings, app tests.
3. **Slice 3 — polish and docs:** settings-sensitive edge cases (week start, 12/24h label),
   screenshot baseline update + compare, `docs/PROGRESS.md` / `docs/DEVIATIONS.md` entries.

Each slice follows the repo gates (fmt, clippy default + gallery, tests both feature sets,
`check_file_lines.py`, Python tests, release build, screenshot regression when UI changes).

### 5.7 Optional later phases (not part of v1)

- **Broader absolute dates:** evaluate `chrono-node-rs` behind a `DateExtractor` trait after
  a second review of its stability/API; adapter must convert UTC/JS reference semantics to
  local date keys and use `is_certain` to avoid implicit noon times.
- **AI fallback:** an explicit opt-in action in the create dialog ("AI 解析") that sends only
  the current title to a user-configured OpenAI-compatible endpoint (cloud or local Ollama),
  requires a preview + confirmation, stores the API key in Windows Credential Manager rather
  than `state.json`, and never runs automatically or blocks core capture. Separate design
  needed for settings UI, error/offline states and privacy copy.
- **Quick-capture bar:** if typed capture becomes the primary path, add a lightweight
  quick-add popover/window (Todoist style) reusing the same `parse_task_input` core.

## 6. Open decisions before implementation

1. **Scope of languages:** zh + en both fully authored in v1 (assumed), or English first?
2. **Entry point:** preview inside the existing create dialog (recommended), or a separate
   quick-capture bar as well?
3. **Token syntax:** accept `#list` and `p1`–`p4` explicitly in addition to natural phrases?
4. **LLM:** confirm no LLM in v1; is an opt-in cloud/local fallback wanted on the roadmap?
5. **Edit mode:** keep recognition create-only (recommended) or allow explicit re-parse of
   an existing task title?

## 7. References

- Todoist Quick Add help: https://www.todoist.com/help/todoist/features/use-task-quick-add-in-todoist-va4Lhpzz
- Todoist Ramble (LLM voice capture): https://www.todoist.com/ramble
- TaskPocket, "Natural-language task entry, without a language model": https://taskpocket.io/features/natural-language-capture/
- chrono-node-rs crates.io page: https://crates.io/crates/chrono-node-rs
- dateoxide-core crates.io page: https://crates.io/crates/dateoxide-core
- chinese-rrule crates.io page: https://crates.io/crates/chinese-rrule
- chrono-english crates.io page: https://crates.io/crates/chrono-english
- natural-date crates.io page: https://crates.io/crates/natural-date
- Qwen3-0.6B GGUF size/RAM: https://aihub.qualcomm.com/compute/models/qwen3_0_6b