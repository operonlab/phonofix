# Phonofix third-party data

Phonofix code is distributed under the [MIT license](LICENSE). The following data retain their upstream terms. Each license link points to its complete text in the repository. The CLI prints the notices and license texts with `phonofix licenses`.

| Source | Copyright and attribution | License | Material included and changes |
| --- | --- | --- | --- |
| [CMUdict](https://github.com/cmusphinx/cmudict) | © 1993–2015 Carnegie Mellon University | [BSD-2-Clause](crates/phonofix/data/cmudict.LICENSE) | The pronunciation dictionary is embedded as cmudict.dict. The loader selects primary pronunciations and maps ARPAbet to IPA. |
| [g2p_en](https://github.com/Kyubyong/g2p) | Kyubyong Park and Jongseok Kim | [Apache-2.0](crates/phonofix/data/g2p_en.LICENSE) | **Modified weights.** Phonofix transposes the weight matrices from checkpoint20.npz and repacks the tensors in fixed order as little-endian float32 in gru.bin. The source package stores the same bytes as Base64 and decodes them at build time. |
| [pypinyin](https://github.com/mozillazg/python-pinyin) | © 2016 mozillazg, 闲耘 | [MIT](crates/phonofix/data/pypinyin.LICENSE) | Character and phrase readings are extracted into pinyin_chars.json and pinyin_phrases.json with one reading per position. |
| [jieba](https://github.com/fxsjy/jieba) | © 2013 Sun Junyi | [MIT](crates/phonofix/data/jieba.LICENSE) | The dictionary is bundled as jieba_dict.txt with the wordlist feature. Phonofix reads words and frequencies and ignores part-of-speech tags. |
| [OpenCC TSCharacters](https://github.com/BYVoid/OpenCC/blob/master/data/dictionary/TSCharacters.txt) | Carbo Kuo (BYVoid) and OpenCC contributors | [Apache-2.0](crates/phonofix/data/opencc.LICENSE) | Bundled as ts_chars.txt. Folding uses the first simplified character for each traditional character. |
| [mecab-ipadic](https://github.com/taku910/mecab/tree/master/mecab-ipadic) | © 2000–2003 Nara Institute of Science and Technology (NAIST), including material from ICOT Free Software | [NAIST-2003, including ICOT conditions](crates/phonofix/data/ipadic.LICENSE) | Only katakana surface forms are extracted into katakana_words.txt. The separate katakana_extra.txt list is original to Phonofix. Two trailing non-text bytes (0xF7 0xF7) were removed from the license after the final paragraph. |
