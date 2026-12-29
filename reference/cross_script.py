import json,os,random,re,logging,collections
logging.disable(50)
from phonofix import EnglishEngine,JapaneseEngine
from phonofix.backend import get_chinese_backend
from phonofix.languages.english.phonetic_impl import _weighted_distance as W
en=EnglishEngine();N=en.phonetic._normalize_ipa_for_distance
def ipa(t):return N(''.join(en.backend.to_phonetic(x) for x in en.tokenizer.tokenize(t))).replace('tʃ','ʧ').replace('dʒ','ʤ')
I=dict(b='p',p='p',m='m',f='f',d='t',t='t',n='n',l='l',g='k',k='k',h='h',j='ʤ',q='ʧ',x='ʃ',zh='ʤ',ch='ʧ',sh='ʃ',r='ɹ',z='z',c='s',s='s',y='j',w='w')
F={'a':'ɑ','o':'o','e':'ə','i':'i','u':'u','v':'u','ai':'aɪ','ei':'eɪ','ao':'aʊ','ou':'oʊ','an':'æn','en':'ən','ang':'ɑŋ','eng':'əŋ','ong':'oŋ','ia':'jɑ','ie':'jɛ','iao':'jaʊ','iu':'ju','ian':'jɛn','in':'ɪn','iang':'jɑŋ','ing':'ɪŋ','iong':'joŋ','ua':'wɑ','uo':'wo','uai':'waɪ','ui':'weɪ','uan':'wɑn','un':'wən','uang':'wɑŋ','ue':'jɛ','ve':'jɛ','er':'əɹ'}
def syl(s):
    for i in('zh','ch','sh'):
        if s.startswith(i):a,f=i,s[2:];break
    else:a,f=(s[0],s[1:]) if s and s[0] in I else ('',s)
    if a in('zh','ch','sh','r','z','c','s') and f=='i':return I[a]+'ə'
    if a=='y' and f[:1]=='i':a=''
    if a=='w' and f=='u':a=''
    return I.get(a,'')+F.get(f,f)
b=get_chinese_backend()
zh=lambda t:''.join(syl(x) for x in b.get_pinyin_syllables(t))
R={'sh':'ʃ','ch':'ʧ','ts':'s','j':'ʤ','y':'j','r':'l','g':'g'}
ja=JapaneseEngine()
def jp(t):
    r=ja.phonetic.to_phonetic(t).replace(' ','').lower();r=re.sub(r'(.)\1',r'\1',r).replace('ou','o')
    for k,v in R.items():r=r.replace(k,v)
    return r
T=['Haiku','Opus','Claude','Sonnet','Gemini','Redis','Docker','Python','Kafka','Codex','Celery','Anthropic','Terraform','Kubernetes','issues','tool','session','Vercel','Grafana','Notion']
TI={t:ipa(t) for t in T}
