"""
英文發音系統實作模組

本模組只負責：
- IPA 表示法的正規化（供距離計算）
- IPA 字串相似度計算（加權編輯距離）

G2P（文字 -> IPA）、espeak-ng/phonemizer 初始化與快取由 backend 單一真實來源負責：
- phonofix.backend.english_backend.EnglishPhoneticBackend
"""

from __future__ import annotations

from functools import lru_cache

from phonofix.backend import EnglishPhoneticBackend, get_english_backend
from phonofix.core.phonetic_interface import PhoneticSystem

from .config import EnglishPhoneticConfig

_VOWELS = frozenset("aeiouɪɛæɑɔʌəɐʊɚɝɜᵻ")
_WEAK = frozenset("jwh")


@lru_cache(maxsize=1024)
def _substitution_costs(a: str) -> dict[str, float]:
    """音素 a 換成其他音素的成本：同音 0、同群組 0.3、母音互換或口音常見的互換 0.5；不在表裡的是 1"""
    costs = dict.fromkeys(_VOWELS, 0.5) if a in _VOWELS else {}
    for group in EnglishPhoneticConfig.FUZZY_PHONEME_GROUPS:
        if a in group:
            costs.update(dict.fromkeys(group, 0.3))
    for pair in EnglishPhoneticConfig.ACCENT_PHONEME_PAIRS:
        if a in pair:
            for b in pair:
                costs[b] = min(costs.get(b, 1.0), 0.5)
    costs[a] = 0.0
    return costs


@lru_cache(maxsize=50000)
def _weighted_distance(a: str, b: str) -> float:
    """
    加權編輯距離。

    只用這一把尺：先前取「原始／群組／子音骨架」三種距離的最小值，任何一種湊巧接近就算命中，
    stage 會被當成 same page。

    母音與弱音常被吞掉或補出來，增刪只算 0.6；子音增刪算 1。
    """
    light = _VOWELS | _WEAK
    gaps_b = [0.6 if ch in light else 1.0 for ch in b]
    row = [0.0] * (len(b) + 1)
    for j, gap in enumerate(gaps_b):
        row[j + 1] = row[j] + gap
    # 內圈刻意不呼叫函式：這是模糊比對最熱的一段
    for ca in a:
        costs = _substitution_costs(ca)
        gap_a = 0.6 if ca in light else 1.0
        diagonal = row[0]
        left = row[0] = diagonal + gap_a
        for j, cb in enumerate(b):
            above = row[j + 1]
            best = diagonal + (costs[cb] if cb in costs else 1.0)
            if above + gap_a < best:
                best = above + gap_a
            if left + gaps_b[j] < best:
                best = left + gaps_b[j]
            diagonal = above
            left = row[j + 1] = best
    return row[-1]


class EnglishPhoneticSystem(PhoneticSystem):
    """
    英文發音系統（IPA distance / fuzzy match）

    注意：
    - `to_phonetic()` 會委派給 backend 做 G2P，再做必要的 IPA 正規化。
    - 相似度計算只針對 IPA 字串，不直接依賴 phonemizer。
    """

    def __init__(self, backend: EnglishPhoneticBackend | None = None) -> None:
        """
        初始化英文發音系統。

        Args:
            backend: 可選 backend（未提供則取得英文 backend 單例）

        注意：
        - backend 會負責 phonemizer/espeak-ng 初始化與快取
        - 本類別專注在 IPA 正規化與相似度計算
        """
        self._backend = backend or get_english_backend()

    def to_phonetic(self, text: str) -> str:
        """
        將文字轉換為 IPA（並做距離計算用的正規化）。

        流程：
        - 委派 backend 做 G2P（文字 -> IPA）
        - 去除空白/長音等符號，使距離計算更穩定
        """
        ipa = self._backend.to_phonetic(text)
        return self._normalize_ipa_for_distance(ipa)

    def are_fuzzy_similar(self, phonetic1: str, phonetic2: str) -> bool:
        """
        判斷兩個 IPA 是否可視為模糊相似（符合容錯閾值）。

        這是一個 convenience wrapper，內部呼叫 `calculate_similarity_score()`。
        """
        _, is_match = self.calculate_similarity_score(phonetic1, phonetic2)
        return is_match

    def calculate_similarity_score(self, phonetic1: str, phonetic2: str) -> tuple[float, bool]:
        """
        計算 IPA 相似度分數

        Returns:
            (error_ratio, is_fuzzy_match)
            error_ratio: 0.0 ~ 1.0 (越低越相似)
            is_fuzzy_match: 是否通過模糊匹配閾值
        """
        raw1 = self._normalize_ipa_for_distance(phonetic1)
        raw2 = self._normalize_ipa_for_distance(phonetic2)

        max_len = max(len(raw1), len(raw2))
        min_len = min(len(raw1), len(raw2))
        if max_len == 0:
            return 0.0, True

        if min_len > 0 and (max_len - min_len) / min_len > 0.8:
            return 1.0, False

        error_ratio = _weighted_distance(raw1, raw2) / max_len
        tolerance = self.get_tolerance(max_len)

        if raw1 and raw2 and not self._are_first_phonemes_similar(raw1, raw2):
            tolerance = min(tolerance, 0.15)

        return error_ratio, error_ratio <= tolerance

    def _normalize_ipa_for_distance(self, ipa: str) -> str:
        """
        將 IPA 正規化成適合距離計算的形式。

        目的：
        - 去除空白與長音符號（ː）
        - 統一一些 IPA 表示差異（例如 ɚ/ɝ -> ə，ɡ -> g）
        """
        ipa = (ipa or "").replace(" ", "")
        ipa = ipa.replace("ː", "")
        ipa = ipa.replace("ɚ", "ə").replace("ɝ", "ə")
        ipa = ipa.replace("ɡ", "g")
        return ipa

    def _are_first_phonemes_similar(self, phonetic1: str, phonetic2: str) -> bool:
        """
        檢查首音是否相容（作為額外保守門檻）。

        - 若首音差異過大，常代表完全不同詞彙，即使後續距離小也可能是誤命中
        - 首音同群組、或屬於口音常見的互換，都算相容
        """
        if not phonetic1 or not phonetic2:
            return True

        first1 = phonetic1[0]
        first2 = phonetic2[0]

        return _substitution_costs(first1).get(first2, 1.0) <= 0.5

    def get_tolerance(self, length: int) -> float:
        """
        根據 IPA 長度選擇容錯閾值（越短越嚴格）。

        直覺：
        - 短詞換掉一個子音就是另一個字（open / Opus），因此 tolerance 低
        - 真實誤聽的加權距離多落在 0.24 以下，0.25 以上幾乎都是不相干的單字
        """
        if length <= 3:
            return 0.15
        return 0.17 if length <= 5 else 0.25
