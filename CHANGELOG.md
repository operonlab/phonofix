# Changelog

This project follows Semantic Versioning (SemVer).

> Note: Before `1.0.0` (i.e., in `0.x`), the API may include breaking changes. For the stable public surface, follow the official entry points documented in `README.md`.

## [Unreleased]

### Changed

- The repository moved to `operonlab/phonofix`.

### Fixed

- **English fuzzy matching stays inside one phrase.** Windows were built from neighbouring Latin tokens no matter what stood between them, so `CPU 跟 GPT` or two letters a whole Chinese clause apart could be replaced as one term. Tokens now join only across spaces, `. _ ' / -` and an unspaced comma, never across the end of a sentence, and a window can no longer start or end in the middle of an acronym (`API` became `MCPI`).
- **Spelled-out words are compared as letters.** All-caps words, single letters and vowelless words (`ACP`, `zsh`, `M C P`) match only a term with the same letters; their IPA is a run of letter names that resembles too much. An acronym misheard as a different acronym now needs an explicit alias. Digits, `+` and `#` belong to the name: `GPT-3` is not `GPT-4`, `C` is not `C#`.
- **One English distance instead of the best of three.** The similarity was the minimum of raw, phoneme-group and consonant-skeleton distances, so `stage` passed for `same page`. It is now a single weighted edit distance with a threshold of 0.25 (0.17 up to five phonemes). Swaps that accents produce (final p/t/k, f/p, th/s, v/w, a vocalised final l) cost less than unrelated ones.
- **Chinese fuzzy matching compares syllable by syllable, with tones.** Edit distance over the joined pinyin put `時間` (shijian) next to `失焦` (shijiao). A two-character term now tolerates one tone or one known confusion, not both; longer terms tolerate proportionally more. An accent (zh/z, n/l, r/l, f/h, final n/ng) shifts every syllable of a term the same way, so each habit is counted once per term: `司僧` is recognised as `師生`, and `r` heard as `l` is compared at all. Letters and digits inside a Chinese term must match exactly. Terms that mix Chinese and Latin keep the previous comparison.
- **Aliases that sound the same are all kept.** De-duplication by sound, meant for generated variants, also dropped aliases the user had listed. The default limit of 30 no longer cuts user aliases either; an explicit `max_variants` still caps the whole list. Applies to Chinese, English and Japanese.

- **The performance gate measures something.** It had passed since 0.4.0 without timing anything: `phonofix.bench.runner` had no entry point, so the CI command exited 0 in 0.1 s and wrote no file, its default engine was a no-op, and the workflow had been switched off by GitHub for inactivity. It now compares a change with the code it starts from, on one machine: function calls (identical for identical code, limit +10%) and CPU time (limit 2x). "Could not be measured" exits 2 and is never a pass.

### Removed

- `run_suite`, `run_scenario`, `check_ci_thresholds` and the suite constants of `phonofix.bench.runner`. They timed fakes against absolute ops/sec; nothing outside their own tests used them.

## [cli-0.2.1] - 2026-12-30

### Fixed

- Punctuation after an English word was dropped when the word was corrected: `mcp...` became `MCP`, `soonet!` became `Sonnet`. It now stays (`MCP...`, `Sonnet!`). Names that end in it, such as `C++`, `C#` and `Yahoo!`, are matched as before.

### Changed

- `--word-guard` also covers English: a single lowercase word that is ordinary English (`types`, `opens`, `section`) is no longer replaced because it sounds like a term. Listed aliases, `convert`, a change of case only, capitalized words and phrases of several words are still corrected.

## [cli-0.2.0] - 2026-12-30

### Added

- `correct --stream` corrects standard input line by line and returns each line at once, for live captions. Keywords only see that line. With `--json`, one object per line.
- `correct --out-dir DIR FILE…` corrects several files in one go and never touches the originals. `--force` replaces earlier outputs.
- `correct --jobs N` limits how many threads are used. The default is the number of available cores, up to eight. The result is the same for any number.

### Changed

- Much faster with large dictionaries. With 1,000 terms on a text of about 100,000 characters, on an Apple silicon Mac: Japanese terms that sound almost alike 10 s to under 1 s (worst case 38 s to under 1 s), English phrases with the same first word 14 s to about 1 s, unrelated Japanese terms 2.3 s to about 0.5 s. Long texts are also split at line breaks and corrected in parallel, which is faster again. Except for the fix below, corrections are unchanged.

### Fixed

- When two Japanese terms sounded equally close (佐藤一郎, 佐藤市郎), the same input could give a different one on each run. The term listed first in the dictionary now wins.

## [cli-0.1.0] - 2026-12-29

First release of the Rust command-line tool. It has its own version numbers and `cli-v*` tags; the Python package continues as `v*`.

### Added

- **`phonofix`, one executable for Chinese, English, Japanese and Korean**, without Python or espeak-ng. It gives the same Chinese and English corrections as the Python engine paired with its bundled English pronunciation data, and adds literal word conversion (`convert`), cross-script matching, a guard for ordinary Chinese words, and pinyin input.

### Known limits

- About 62 MB, most of it the embedded Japanese dictionary.
- Japanese and Korean were checked on synthesized speech, not on recordings of people.
- A dictionary of around 1,000 terms that differ from each other by one or two sounds can take tens of seconds on a full article.

## [0.5.1] - 2026-12-01

### Fixed

- **English exact matches end at a word.** An alias directly followed by an ASCII `.` or `!` was never replaced (`Use the SDK.` came back unchanged): the tokenizer keeps a trailing `.` / `!` inside the token for `Node.js` and `Go!`, and the boundary check only knew the end of `SDK.`. `+` and `#` stay part of the token, so `C++` and `C#` are untouched.
- **An alias no longer matches inside a short all-caps token.** All-caps tokens of up to five letters are split letter by letter for fuzzy IPA, and those positions were used as exact boundaries, so `RAM` matched inside `RAMP`.

## [0.5.0] - 2026-09-16

### Added

- **`mode="exact"` on `correct()`** — skips fuzzy candidate generation while keeping scoring, conflict resolution and replacement intact. TTS pre-processing dictionaries are hand-curated and their input is text the author wrote, so a fuzzy hit there is always a corruption, and `enable_surface_variants=False` did not cover it (it only drops generated surface variants, not the phonetic pipeline). Measured against a Traditional Chinese narration corpus, one entry per dictionary: `CLI、MCP` became `CLramCP`, `固定帳單` became `固定漲到`. Both `ChineseCorrector` and `EnglishCorrector` inherit the guard from `PipelineCorrectorBase.correct()`.

### Changed

- `CLAUDE.md` rewritten against the v0.4 codebase.
- GitHub Actions pinned to commit SHAs.

## [0.4.0] - 2026-05-26

### Added

- **Tier 1-3 fuzzy hash path** for 4 languages (zh/ja/en/ko). Per-language adapters: zh canonical_key + ja normalized_cache + en Double Metaphone (jellyfish) + ko jamo decompose with `KOREAN_CONFUSION_MAP_JAMO`.
- **Tier 5 fallback** to legacy `fuzzy_buckets` for "rule-outside substitution" cases. Default `enable_tier5_fallback=True` gives 100% v0.3.x parity; set `False` for ~3× speed (literal-hit case stays fast either way).
- **`pyahocorasick` C extension** replaces self-impl AC engine. Real-data measured: normal query 7-9× faster, delete-1 ~5×, memory 100×+ smaller.
- **AC delete-1 expansion** (Tier 3) for 1-char-deletion fuzzy via `core/ac_expansion.py`.
- **Korean support (experimental)**: `KoreanPhonemizer` + 17 syllable / 10 jamo confusion rules (8 paper-cited + Zeroth real-data 7 補). `KOREAN_STATUS="experimental"` flag, 61.9% measured coverage on Zeroth-20 (below 70% target — caller should retest with own dataset).
- **macOS auto-detect `espeak-ng`** library path (brew install — no env var needed).
- **DictRuntime atomic snapshot** + `add_terms` / `remove_terms` hot reload (< 1ms on 10K terms).
- **StreamBuffer** `feed` / `flush` with crossing-hit retract + duplicate suppression.
- **AsyncEventQueue** + `trace_id` contextvar for `on_event` async dispatch.
- **5 CLI subcommands**: `phonofix lint / build / correct / bench / migrate`.
- **Bench suite** + GitHub Actions perf regression gate (`.github/workflows/perf.yml`).
- New OSS hygiene: `LICENSE` / `SECURITY.md` / `CONTRIBUTING.md` / `RELEASE.md`.

### Changed

- Speed: zh small dict literal-hit ~48× (2.5K → ~120K ops/s); full fuzzy with Tier 5 ON ~2-3× v0.3.x (LLM exact-hit hot path very fast).
- `phonofix.ChineseEngine` / `JapaneseEngine` / `EnglishEngine` remain backward-compatible (走 v0.3.x path; thin-compat layer + `DeprecationWarning` planned for v0.5.0 with ≥ 3-month grace).
- Dict yaml schema v2 introduced (`mode: protect | replace`); v1 still loaded via `phonofix migrate dict-v1.yaml --out v2.yaml`.

### Fixed

- Canonical auto-protect mask integrated into new `PhoneticMatcher` (carried from v0.3.2 P0).
- Tier 1 overlap priority: longest-span exact > Tier 1 > Tier 3 delete-1 (Codex audit B.1).
- `add_terms` / `remove_terms` now invalidates Tier 5 legacy corrector cache (reviewer P1).
- zh Tier 1 pinyin offset drift on ASCII/punctuation input (`errors="default"` preserves 1:1 char alignment — Codex audit B.3).
- Tier 5 event payload schema unified (nullable `start/end/term/canonical/original_alias` for caller dispatch — Codex audit A.4).

### Dependencies

- Added `pyahocorasick>=2.1.0`, `jellyfish>=1.2.1` to core.
- New optional extras: `[ko]` with `ko-pron + python-mecab-ko`.

### Tests

- 554 in-scope tests passed (+18 adversarial tests via independent reviewer agent + Codex audit).

## [0.3.2] - 2026-05-25

### Fixed

- Canonical literals are now preserved against alias-substring replacement. When a dictionary alias was a substring of its canonical (e.g. alias `北車` of canonical `台北車站`), input containing the canonical literal was being destroyed (`台北車站` → `台台北車站站`). Canonicals are now auto-added to the protection mask. Affects all three languages — the bug lived in the language-neutral pipeline (#1).
- Chinese and English `resolve_conflicts` now use a `(score, -length)` sort key to prefer longer matches on score ties, matching the existing Japanese behavior. Prevents short aliases from winning over longer aliases that fully cover the same span.

### Tests

- Added `tests/test_canonical_substring_preservation.py` — 7 regression tests covering ch/ja canonical-literal preservation, alias-still-replaceable, mixed input, and phonetic-alias cases.
- Adjusted two `tests/test_performance_guards.py` fuzzy-bucket tests whose inputs were dictionary canonicals; they now explicitly clear `protected_terms` to exercise the fuzzy path (the new auto-protect short-circuits earlier — same final output, faster).

## [0.3.1] - 2025-12-16

### Changed

- Refreshed the README header section: added the project logo and badges (PyPI/Python versions/License/Snapshot/Changelog) and normalized links to the latest repository.
- Added `assets/images/logo.png` for documentation use.

## [0.3.0] - 2025-12-16

### Breaking Changes

- Minimum Python version is now `>=3.10` (see `pyproject.toml`).
- The stable public API is engine-first: `ChineseEngine` / `EnglishEngine` / `JapaneseEngine`. Legacy `UnifiedEngine` / `UnifiedCorrector` / streaming entry points are no longer treated as stable public API (migrate using the latest examples in `README.md`).
- `import phonofix` is now lightweight via PEP 562 lazy imports, avoiding importing/initializing heavy dependencies at import time (e.g., `phonemizer` / `pypinyin` / `cutlet` / `fugashi`).

### Added

- Japanese support: `JapaneseEngine`, a romaji phonetic system, tokenization, and fuzzy variant generation.
- Observability & failure policy: `on_event` callback support, `trace_id`, and unified `mode` / `fail_policy` behavior (e.g., degrade vs. raise when fuzzy fails).
- Backend & cache stats: unified `get_cache_stats()` schema across Chinese/English/Japanese; English backend supports observable `initialize_lazy()` background initialization.
- Tooling & docs: `tools/snapshot.py` to generate project snapshots (`snapshot.zh-TW.md` / `snapshot.md`).

### Changed

- Modularized the per-language corrector pipeline into `candidates` / `filters` / `indexing` / `scoring` / `replacements` modules for maintainability.
- Made Japanese exact-match more conservative to avoid short romaji aliases matching inside longer tokens (e.g., `ai` inside `kaihatsu`).

### Fixed

- `initialize_lazy()` background initialization failures are now observable via backend stats, with test coverage to prevent silent failures.
