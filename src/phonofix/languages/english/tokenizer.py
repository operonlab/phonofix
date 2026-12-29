"""
英文分詞器實作模組

實作基於正規表達式的英文分詞處理。
"""

import re
from typing import List, Tuple

from phonofix.core.tokenizer_interface import Tokenizer


class EnglishTokenizer(Tokenizer):
    """
    英文分詞器

    功能:
    - 將英文文本分割為單字 (Word)
    - 忽略標點符號與空白，僅提取單字內容
    - 提供單字在原始文本中的位置索引
    """

    TOKEN_PATTERN = re.compile(r"[A-Za-z0-9]+(?:[+#.!]+[A-Za-z0-9]+)*[+#.!]*")

    # 同一個詞被聽成幾段時，段與段之間只會有這些；隔著中文、標點或別的符號就不是同一個詞
    # （緊貼的逗號例外：Whisper 會把 Claude Code 寫成 Cloud,Code）
    WINDOW_GAP_PATTERN = re.compile(r"[ \t._'/-]{0,2}|,")

    _DOTTED_LETTER_PATTERN = re.compile(r"[A-Za-z]\.")

    @classmethod
    def can_join(cls, text: str, left: Tuple[int, int], right: Tuple[int, int]) -> bool:
        """相鄰兩個 token 能不能算同一個詞的兩段"""
        gap = text[left[1] : right[0]]
        if not cls.WINDOW_GAP_PATTERN.fullmatch(gap) or ("." in gap and gap != "."):
            return False
        left_token = text[left[0] : left[1]]
        if gap and left_token[-1] in ".!":
            # 句尾標點會併進 token，後面接空白就是下一句；只有 M. C. P. 這種寫法例外
            return bool(
                cls._DOTTED_LETTER_PATTERN.fullmatch(left_token)
                and cls._DOTTED_LETTER_PATTERN.fullmatch(text[right[0] : right[1]])
            )
        return True

    SPELLED_WORD_PATTERN = re.compile(
        r"(?:[A-Za-z]|[A-Z]{2,5}|[B-DF-HJ-NP-TV-XZb-df-hj-np-tv-xz]{2,5})[+#.!]*"
    )

    @staticmethod
    def is_spelled_word(word: str) -> bool:
        """
        這個字是不是逐字母唸的（API、zsh、單一字母），而不是當成單字唸

        短的全大寫字與沒有母音的短字都算；它們的 IPA 是字母名稱串起來的，
        拿去跟一般單字比音近沒有意義。
        """
        return EnglishTokenizer.SPELLED_WORD_PATTERN.fullmatch(word) is not None

    def tokenize(self, text: str) -> List[str]:
        r"""
        將英文文本分割為單字列表

        使用模式 `[A-Za-z0-9]+(?:[+#.!]+[A-Za-z0-9]+)*[+#.!]*` 捕捉常見技術詞尾符號
        （C++/F#/Go!/Node.js），避免替換時漏掉符號而破壞原字串。
        例如 "Hello, C++!" -> ["Hello", "C++"]。

        Args:
            text: 輸入英文文本

        Returns:
            List[str]: 單字列表
        """
        tokens: List[str] = []
        for match in self.TOKEN_PATTERN.finditer(text):
            token = match.group(0)
            if token.isalpha() and token.isupper() and len(token) <= 5:
                tokens.extend(list(token))
            else:
                tokens.append(token)
        return tokens

    def get_word_indices(self, text: str) -> List[Tuple[int, int]]:
        """
        取得每個「整個字」的 (start, end)，不把全大寫縮寫拆成逐字母

        exact 比對的邊界檢查用這個；`get_token_indices` 的逐字母切分是給
        fuzzy 算 IPA 用的，拿來當邊界會讓 alias 在縮寫中間命中。
        """
        return [match.span() for match in self.TOKEN_PATTERN.finditer(text)]

    def get_token_indices(self, text: str) -> List[Tuple[int, int]]:
        """
        取得每個單字在原始文本中的起始與結束索引

        Args:
            text: 輸入英文文本

        Returns:
            List[Tuple[int, int]]: 每個單字的 (start_index, end_index) 列表
        """
        indices: List[Tuple[int, int]] = []
        for match in self.TOKEN_PATTERN.finditer(text):
            start, end = match.span()
            token = match.group(0)
            if token.isalpha() and token.isupper() and len(token) <= 5:
                for offset in range(len(token)):
                    indices.append((start + offset, start + offset + 1))
            else:
                indices.append((start, end))
        return indices
