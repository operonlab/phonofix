"""模糊比對的精準度：音近但不該動的文字要原封不動，該修的照樣修。"""

import pytest

from phonofix import ChineseEngine, EnglishEngine

EN_TERMS = ["MCP", "Codex", "Claude Code", "same page", "Redis", "Opus", "session", "Vue.js"]
ZH_TERMS = ["失焦", "實作", "骨架", "起手式", "自動套用", "同事到職", "餘裕"]


@pytest.fixture(scope="module")
def en():
    return EnglishEngine().create_corrector(EN_TERMS)


@pytest.fixture(scope="module")
def zh():
    return ChineseEngine().create_corrector(ZH_TERMS)


@pytest.mark.parametrize(
    "text",
    [
        # 視窗不能跨過中文、標點去湊一個詞
        "甚至有 AI 的情況下做一套 P O C",
        "A主線加B",
        "CPU 跟 GPT 都很閒",
        "A＋B",
        "in AI. MC 很多",
        # 不能從縮寫中間切開
        "API 馬上到上限",
        "ACP 協定",
        "S O P 就是食譜",
        # 逐字母唸的字不跟單字比音近
        "zsh 設定",
        "mbp 連不上",
        "NET 版本",
        # 沒有字母、或會吃掉數字
        "共 7 個",
        "codex-1 分支",
        # 只有部分音素像
        "stage 環境",
        "storage 滿了",
        "resize 視窗",
        "open 起來",
    ],
)
def test_english_leaves_unrelated_text_alone(en, text):
    out = en.correct(text)
    assert out.lower() == text.lower()


@pytest.mark.parametrize(
    "text, expected",
    [
        ("用 call Dex 寫", "用 Codex 寫"),
        ("cloud cold 很好用", "Claude Code 很好用"),
        ("sa page 打開", "same page 打開"),
        ("接 M C P 進來", "接 MCP 進來"),
        ("接 MC P 進來", "接 MCP 進來"),
        ("接 mcp 進來", "接 MCP 進來"),
        ("View JS 專案", "Vue.js 專案"),
    ],
)
def test_english_still_repairs_mishearings(en, text, expected):
    assert en.correct(text) == expected


@pytest.mark.parametrize(
    "text",
    ["這段時間很忙", "這個事件", "同時處理兩件事", "同時UI也要改", "自動啟動之後", "看不出個架", "生活實踐"],
)
def test_chinese_leaves_unrelated_text_alone(zh, text):
    assert zh.correct(text) == text


@pytest.mark.parametrize(
    "text, expected",
    [
        ("先開始實做", "先開始實作"),  # 同音
        ("畫面師焦了", "畫面失焦了"),  # 同音
        ("這是起手勢", "這是起手式"),
        ("把古架搭好", "把骨架搭好"),
        ("自動逃用設定", "自動套用設定"),  # 差一個聲調
    ],
)
def test_chinese_still_repairs_mishearings(zh, text, expected):
    assert zh.correct(text) == expected


@pytest.mark.parametrize(
    "term, heard",
    [
        ("師生", "司僧"),  # 平翹舌，兩個字都偏
        ("成長", "曾駔"),
        ("政治中心", "贈自宗心"),
        ("精英", "金因"),  # 前後鼻音
        ("寧靜", "您進"),
        ("師生", "司森"),  # 平翹舌加前後鼻音
        ("程式設計", "岑四色計"),
        ("能量", "棱亮"),  # n/l
        ("熱門", "樂門"),  # r/l
        ("柔軟", "樓卵"),
        ("瑞芳", "瑞慌"),  # f/h
        ("反覆", "緩戶"),
    ],
)
def test_chinese_accent_shifts_every_syllable(term, heard):
    """口音是整個詞照同一種規律偏，不能因為每個字都偏就當成別的詞"""
    corrector = ChineseEngine().create_corrector([term])
    assert corrector.correct(f"我說{heard}對吧") == f"我說{term}對吧"


def test_chinese_counts_tone_and_syllable_together():
    """兩字詞容得下一個聲調或一個模糊音，兩種疊在一起就是別的詞"""
    zh = ChineseEngine().create_corrector(["牛奶"])
    assert zh.correct("買流奶") == "買牛奶"
    assert zh.correct("買妞奶") == "買牛奶"
    assert zh.correct("買六奶") == "買六奶"


@pytest.mark.parametrize(
    "engine, term, aliases",
    [
        (ChineseEngine, "起手式", ["棄醜式", "氣醜式"]),
        (EnglishEngine, "Kubernetes", ["blue", "blew"]),
    ],
)
def test_user_aliases_with_the_same_sound_are_all_kept(engine, term, aliases):
    corrector = engine().create_corrector({term: aliases})
    for alias in aliases:
        assert corrector.correct(f"說 {alias} 吧", mode="exact") == f"說 {term} 吧"
