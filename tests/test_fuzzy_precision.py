"""模糊比對的精準度：音近但不該動的文字要原封不動，該修的照樣修。"""

import pytest

from phonofix import ChineseEngine, EnglishEngine, JapaneseEngine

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
        "AMCP 跟 MCPC",
        "ACP 協定",
        "S O P 就是食譜",
        # 逐字母唸的字不跟單字比音近
        "zsh 設定",
        "mbp 連不上",
        "NET 版本",
        # 沒有字母、或會吃掉數字
        "共 7 個",
        "Codex-1 分支",
        # 句尾標點之後是下一句
        "he said call. Dex is good",
        "I like cloud. Cold weather",
        "end of M. C P starts",
        "call .Dex",
        # 只有部分音素像
        "stage 環境",
        "storage 滿了",
        "resize 視窗",
        "open 起來",
    ],
)
def test_english_leaves_unrelated_text_alone(en, text):
    assert en.correct(text) == text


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
        ("接 M. C. P. 進來", "接 MCP 進來"),
        ("用 Cloud,Code 寫", "用 Claude Code 寫"),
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
        ("南寧", "藍零"),  # n/l
        ("熱門", "樂門"),  # r/l
        ("柔軟", "樓卵"),
        ("復發", "互花"),  # f/h
        ("反覆", "緩戶"),
        ("翁生", "溫森"),  # 特例表裡的音節也算同一種口音
        ("策略", "策列"),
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
        (JapaneseEngine, "東京", ["橋", "端", "箸"]),
        (ChineseEngine, "起手式", ["棄醜式", "氣醜式"]),
        (EnglishEngine, "Kubernetes", ["blue", "blew"]),
    ],
)
def test_user_aliases_with_the_same_sound_are_all_kept(engine, term, aliases):
    corrector = engine().create_corrector({term: aliases})
    for alias in aliases:
        assert corrector.correct(f"說 {alias} 吧", mode="exact") == f"說 {term} 吧"


@pytest.mark.parametrize("engine", [ChineseEngine, EnglishEngine, JapaneseEngine])
def test_default_variant_cap_does_not_cut_user_aliases(engine):
    aliases = [f"別名{i}" for i in range(35)]
    corrector = engine(enable_surface_variants=False).create_corrector({"專有名詞": aliases})
    kept = {item["term"] for item in corrector.search_index if item["is_alias"]}
    assert kept == set(aliases)


@pytest.mark.parametrize(
    "term, text",
    [
        ("GPT-4", "GPT 很強"),
        ("GPT-4", "GPT-3 很強"),
        ("H2O", "HO is water"),
        ("K8s", "ks test"),
        ("C++", "我用 C# 寫"),
        ("C#", "Option C"),
        ("codex-1", "codex-2 分支"),
        ("version 2", "version 3 is out"),
        ("Opus 4", "use Opus here"),
    ],
)
def test_digits_and_symbols_are_part_of_the_name(term, text):
    assert EnglishEngine().create_corrector([term]).correct(text) == text


@pytest.mark.parametrize("term, heard", [("HTTP", "http"), ("GRPC", "gRPC"), ("HTTPS", "Https")])
def test_long_acronyms_written_as_one_word(term, heard):
    assert EnglishEngine().create_corrector([term]).correct(f"use {heard}") == f"use {term}"


@pytest.mark.parametrize(
    "term, heard", [("50嵐", "50藍"), ("101大樓", "101大婁"), ("85度", "85渡")]
)
def test_chinese_terms_with_digits(term, heard):
    corrector = ChineseEngine().create_corrector([term])
    assert corrector.correct(f"去{heard}吧") == f"去{term}吧"


@pytest.mark.parametrize(
    "term, heard",
    [("Sonnet", "Sonic"), ("Redis", "Reduce"), ("PyTorch", "Fytorch"), ("Elasticsearch", "ElasticSarp")],
)
def test_english_accent_mishearings(term, heard):
    """中文、印度口音的合成語音經 Whisper large-v3-turbo 轉出來的實際結果"""
    assert EnglishEngine().create_corrector([term]).correct(f"我用 {heard} 做") == f"我用 {term} 做"


@pytest.mark.parametrize("term, heard", [("Vercel", "Wercel"), ("Whisper", "Visper"), ("Thanos", "Sanos")])
def test_english_accent_on_the_first_sound(term, heard):
    assert EnglishEngine().create_corrector([term]).correct(f"use {heard} now") == f"use {term} now"


@pytest.mark.parametrize("term, text", [("101大樓", "去101大頭"), ("24小時", "開24小池"), ("1號2樓", "在1號2口")])
def test_digits_do_not_loosen_the_chinese_budget(term, text):
    assert ChineseEngine().create_corrector([term]).correct(text) == text
