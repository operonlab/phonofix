---
name: phonofix
description: >-
  Repair names and terms that speech recognition or an LLM got wrong, using the
  phonofix CLI: compares by sound against a dictionary you supply (Chinese,
  English, accents included), converts regional wording (視頻→影片), recovers
  English written as Chinese characters or katakana (嗨酷→Haiku), and matches
  numbered pinyin. Use for 逐字稿錯字、專有名詞聽錯、同音字修正、字幕校正、中國用語轉台灣用語、
  fix ASR names, transcript terminology. Not general proofreading or grammar;
  not transcription itself.
io:
  input:
    - mime: "text/plain"
      description: "Transcript or generated text, plus a term dictionary (JSON or YAML)"
  output:
    - mime: "text/plain"
      description: "Corrected text"
    - mime: "application/json"
      description: "Corrected text with every change and its byte range"
---

<!-- doctype: contract -->
# phonofix agent guide

phonofix only replaces terms that are in the dictionary you pass. It ships no
dictionary, so the first job is always: which names and terms matter here?

## Steps

1. **Collect the terms.** Ask the user, or take them from the glossary, the
   script, participant names, or the repo. Write the correct spelling only;
   mishearings do not need to be listed.
2. **Write the dictionary** (JSON or YAML):

   ```json
   {
     "台北車站": [],
     "Nginx": ["engine x"],
     "影片": {"convert": ["視頻"]},
     "程式": {"convert": ["程序"], "exclude_when": ["法律"]}
   }
   ```

3. **Preview with `--json`** and read `changes` before using the text:

   ```sh
   phonofix correct --terms terms.json --json < transcript.txt
   ```

   Each change has `original`, `replacement`, `score` (lower is closer) and
   `start`/`end` as UTF-8 byte offsets into the input.
4. **Fix the wrong ones, then run again.** An ordinary word was replaced: add
   `--protect 那個詞`. A term was missed: add what was actually heard as an alias.
5. Write the result to a new file and tell the user what changed. Keep the
   original.

## Which field

| You want | Use |
|---|---|
| Fix a misheard name, whatever way it was misheard | the term alone |
| A brand whose spelling does not tell its sound (Nginx, Postgres), or an acronym heard as another | `aliases`: how it sounds or what was heard |
| Swap one word for another, no sound involved: regional wording, short forms (北車→台北車站) | `convert` |
| Only when some word is present / never when it is | `keywords` / `exclude_when` |

Regional wording belongs in `convert`. As an alias it also drags in words that
merely sound alike (支持→支援 would turn 資源 into 支援). A word inside a longer
word is left alone (支持率, 小程序): add the longer word as its own entry.

Short forms belong there too. As an alias, 北車 also matches 被車 by sound and cuts
into 東北車站. When one short form can mean several things, list it under each and
let `keywords` decide; the nearest keyword wins, and with none the text stays:

```json
{
  "台北車站": {"convert": ["北車"]},
  "永和豆漿": {"convert": ["永豆", "勇鬥"], "keywords": ["吃", "喝", "早餐"]},
  "勇者鬥惡龍": {"convert": ["勇鬥", "永豆"], "keywords": ["玩", "遊戲", "破關"]}
}
```

永豆 and 勇鬥 sound the same, so recognition may write either; list both.

`keywords` and `exclude_when` look at the whole input, not the sentence. Pass
the text in paragraphs when one part should not affect another.

## Options

| Option | When |
|---|---|
| `--cross-script` | English terms come back as Chinese characters or katakana. Off by default |
| `--word-guard` | Short Chinese terms hit ordinary words (通識 hits 同時). Off by default |
| `--exact` | Text a person wrote, or TTS pre-processing: literal aliases and conversions only |
| `--lang zh` / `en` | One language only; the default `auto` handles both |

## Pinyin

`phonofix pinyin` takes numbered syllables and swaps in Chinese terms. With
[bopomofo-fix](https://github.com/operonlab/bopomofo-fix), text typed with the
wrong input method can be matched to names:

```sh
phonofix pinyin --term 台北車站 "wo3 zai4 tai1 bei3 che1 zhan4"
# wo3 zai4 台北車站
echo "我找 h94t/6c04 開會" | bopomofo-fix --json --pinyin
# take "pinyin" from each match and pass it to phonofix pinyin
```

## Limits

- Matching by sound will sometimes hit a real word that sounds the same (Port
  and fort). Always review `changes`; do not overwrite a source file blindly.
- `--protect` is case-sensitive.
- Two-character Chinese terms and very short English ones are the riskiest.
- Japanese and Korean terms are not supported by this CLI yet.
- Exit code is non-zero with a message on stderr when the dictionary cannot be
  read; the text is then not corrected.
