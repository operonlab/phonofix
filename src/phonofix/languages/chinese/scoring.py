"""
中文 corrector：計分與相似度

集中管理：
- dynamic threshold
- initials pruning
- pinyin similarity（含特殊音節/韻母模糊/Levenshtein）
- 最終 score 計算

效能備註：
- 拼音/聲母計算本身由 `ChinesePhoneticBackend` 提供快取（避免重複呼叫 pypinyin）
- 但在窗口掃描中，仍會在外層預先算好 `segment_initials/segment_syllables` 並傳入，
  以避免同一窗口對多個 item 重複取值（即使有快取，也能減少 Python 層 overhead）。
"""

from __future__ import annotations

from typing import Any

import Levenshtein


def get_dynamic_threshold(*, word_len: int, is_mixed: bool = False) -> float:
    """
    根據詞長動態計算容錯率閾值

    策略:
    - 混合語言詞彙 (如 "C語言"): 容錯率較高 (0.45)
    - 短詞 (<=2): 容錯率低 (0.20)，避免誤匹配
    - 中詞 (3): 容錯率中 (0.30)
    - 長詞 (>3): 容錯率高 (0.40)
    """
    if is_mixed:
        return 0.45
    if word_len <= 2:
        return 0.20
    if word_len == 3:
        return 0.30
    return 0.40


def calculate_pinyin_similarity(
    *,
    engine: Any,
    config: Any,
    utils: Any,
    segment: str,
    target_pinyin_str: str,
    segment_syllables: tuple[str, ...] | None = None,
    target_syllables: tuple[str, ...] | None = None,
) -> tuple[str, float, bool]:
    """
    計算拼音相似度

    結合多種策略:
    1. 特殊音節映射 (如 hua <-> fa)
    2. 韻母模糊匹配 (如 in <-> ing)
    3. Levenshtein 編輯距離

    Returns:
        (str, float, bool): (視窗拼音字串, 錯誤率, 是否為模糊匹配)

    註：
    - 目前 drafts 不保存 `window_pinyin_str`（避免增加資料量），但這個回傳值保留：
      後續若要在 trace/event 中輸出 debug 資訊或做更進階 scoring，可直接使用。
    """
    backend = engine.backend
    window_pinyin_str = backend.to_phonetic(segment)
    target_pinyin_lower = target_pinyin_str.lower()

    # 快速路徑：完全匹配
    if window_pinyin_str == target_pinyin_lower:
        return window_pinyin_str, 0.0, True

    # 音節級特殊音節映射（例如 hua <-> fa），避免「整串拼音」比對失效
    if (
        segment_syllables
        and target_syllables
        and len(segment_syllables) == len(target_syllables)
        and len(segment_syllables) <= 4
    ):
        syllable_map = config.SPECIAL_SYLLABLE_MAP_UNIDIRECTIONAL
        ok = True
        for seg_syl, tgt_syl in zip(segment_syllables, target_syllables):
            if seg_syl == tgt_syl:
                continue
            if tgt_syl not in (syllable_map.get(seg_syl) or ()):
                ok = False
                break
        if ok:
            return window_pinyin_str, 0.0, True

    # 特殊音節匹配
    if len(segment) >= 2 and len(target_pinyin_lower) < 10:
        if utils.check_special_syllable_match(window_pinyin_str, target_pinyin_lower, bidirectional=False):
            return window_pinyin_str, 0.0, True

    # 韻母模糊匹配
    if utils.check_finals_fuzzy_match(window_pinyin_str, target_pinyin_lower):
        return window_pinyin_str, 0.1, True

    # Levenshtein 編輯距離
    dist = Levenshtein.distance(window_pinyin_str, target_pinyin_lower)
    max_len = max(len(window_pinyin_str), len(target_pinyin_lower))
    error_ratio = dist / max_len if max_len > 0 else 0.0
    return window_pinyin_str, float(error_ratio), False


# 逐音節比對的成本。聽錯通常是「音全對、最多一個聲調不同」或「只有一個音節走樣」；
# 口音則是整個詞照同一種規律偏（師生 → 斯森），所以按「用到幾種口音」計，不按音節數計。
_ACCENT_COST = 0.25
_EXTRA_ACCENT_COST = 0.05
_NEAR_SYLLABLE_COST = 0.6
_TONE_COST = 0.25
_SANDHI_TONE_COST = 0.1


def _tone_cost(segment: int, target: int) -> float:
    """聲調差異；輕聲不計，二三聲因連讀變調只算輕微差異"""
    if segment == 5 or target == 5:
        return 0.0
    if {segment, target} == {2, 3}:
        return _SANDHI_TONE_COST
    return _TONE_COST


def get_syllable_budget(word_len: int) -> float:
    """整個詞可容許的總成本：兩字詞只容一處小差異，越長越寬"""
    if word_len <= 2:
        return 0.3
    if word_len == 3:
        return 0.65
    return 0.22 * word_len


def calculate_syllable_error(
    *,
    utils: Any,
    segment_syllables: tuple[str, ...],
    segment_tones: tuple[int, ...],
    target_syllables: tuple[str, ...],
    target_tones: tuple[int, ...],
) -> float | None:
    """
    逐音節比對，回傳平均錯誤率；超出預算或無法對齊時回傳 None。

    不把拼音接成一長串算編輯距離：那樣「時間 shijian」與「失焦 shijiao」只差一個字母，
    整個音節與聲調都不同的事實會被稀釋掉。
    """
    n = len(target_syllables)
    if n == 0 or not (len(segment_syllables) == len(segment_tones) == len(target_tones) == n):
        return None

    # 詞裡的數字必定原樣相符，不能替漢字多掙預算
    budget = get_syllable_budget(sum(1 for syllable in target_syllables if syllable.isalpha()))
    total = 0.0
    accents: set[str] = set()
    for seg, seg_tone, tgt, tgt_tone in zip(
        segment_syllables, segment_tones, target_syllables, target_tones
    ):
        if seg != tgt:
            habits = utils.accent_habits(seg, tgt)
            if habits is None:
                total += _NEAR_SYLLABLE_COST if Levenshtein.distance(seg, tgt) == 1 else 1.0
            else:
                for habit in habits:
                    if habit not in accents:
                        total += _EXTRA_ACCENT_COST if accents else _ACCENT_COST
                        accents.add(habit)
        if seg_tone != tgt_tone:
            total += _tone_cost(seg_tone, tgt_tone)
        if total > budget + 1e-9:
            return None
    return total / n


def calculate_final_score(
    *,
    error_ratio: float,
    item: dict[str, Any],
    has_context: bool,
    context_distance: float | None = None,
) -> float:
    """
    計算最終分數 (越低越好)

    公式: 錯誤率 - 詞彙權重 - 上下文加分
    """
    final_score = float(error_ratio)
    final_score -= float(item["weight"])
    if has_context and context_distance is not None:
        distance_factor = 1.0 - (float(context_distance) / 10.0 * 0.6)
        context_bonus = 0.8 * distance_factor
        final_score -= context_bonus
    return float(final_score)
