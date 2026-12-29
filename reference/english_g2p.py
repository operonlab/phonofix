"""espeak-free English G2P: CMUdict -> camel split -> two-word compound -> small GRU"""
import os,re,sys,types,functools
import numpy as np
X=os.path.dirname(os.path.abspath(__file__))+'/x'
D={}
for l in open(X+'/cmudict/data/cmudict.dict'):
    w,*p=l.split('#')[0].split()
    if '(' not in w:D[w]=p
src=open(X+'/g2p_en/g2p.py').read()
body=src[src.index('class G2p'):src.index('    def __call__')].replace('self.cmu = cmudict.dict()','').replace('self.homograph2features = construct_homograph_dictionary()','').replace('dirname','X_')
ns={'np':np,'os':os,'object':object,'X_':X+'/g2p_en'};exec(body,ns);G=ns['G2p']()
V=dict(AA='ɑ',AE='æ',AH='ʌ',AO='ɔ',AW='aʊ',AY='aɪ',B='b',CH='tʃ',D='d',DH='ð',EH='ɛ',ER='ɚ',EY='eɪ',F='f',G='ɡ',HH='h',IH='ɪ',IY='i',JH='dʒ',K='k',L='l',M='m',N='n',NG='ŋ',OW='oʊ',OY='ɔɪ',P='p',R='ɹ',S='s',SH='ʃ',T='t',TH='θ',UH='ʊ',UW='u',V='v',W='w',Y='j',Z='z',ZH='ʒ')
def ipa(ps):
    o=''
    for p in ps:
        if p in('<unk>','<pad>'):continue
        b=p.rstrip('012');o+='ə' if p=='AH0' else V[b]
    return o
NUM='zero one two three four five six seven eight nine'.split()
LET={c:D.get(c+'.',D.get(c)) for c in 'abcdefghijklmnopqrstuvwxyz'};LET['a']=['EY1']
ABB=set('js ts py rb go rs cs db ml ai ui ux api sql css xml sdk aws gcp'.split())
STAT={'dict':0,'camel':0,'compound':0,'model':0,'letters':0}
@functools.lru_cache(None)
def word(w):
    l=w.lower()
    if len(w)==1 and w.isalpha():return tuple(LET[l])
    if l in ABB or (w.isupper() and len(w)<=5) or not re.search('[aeiouy]',l):
        STAT['letters']+=1;return tuple(p for c in l for p in LET[c])
    if l in D:STAT['dict']+=1;return tuple(D[l])
    parts=re.findall(r'[A-Z]+(?=[A-Z][a-z])|[A-Z]?[a-z]+|[A-Z]+',w)
    if len(parts)>1:STAT['camel']+=1;return tuple(p for x in parts for p in word(x))
    best=None
    for i in range(3,len(l)-2):
        if l[:i] in D and l[i:] in D:
            s=min(i,len(l)-i)
            if best is None or s>best[0]:best=(s,i)
    if best:STAT['compound']+=1;i=best[1];return tuple(D[l[:i]]+D[l[i:]])
    STAT['model']+=1;return tuple(G.predict(l))
def to_ipa(t):
    o=''
    for m in re.findall(r"[A-Za-z]+|\d",t.replace("'",'')):
        o+=ipa(D[NUM[int(m)]]) if m.isdigit() else ipa(word(m))
    return o
def patch():
    from phonofix.backend import english_backend as B
    C=B.EnglishPhoneticBackend
    f=functools.lru_cache(None)(to_ipa)
    C.to_phonetic=lambda s,t:f(t);C.to_phonetic_batch=lambda s,ts:{t:f(t) for t in ts}
    C.initialize=lambda s:setattr(s,'_initialized',True)
if __name__=='__main__':
    for w in 'Kubernetes Postgres Redis Nginx GitHub TypeScript Celery Elasticsearch GraphQL Cloudflare Anthropic Codex Haiku Typeless Vercel Supabase Grafana LangChain PyTorch MCP zsh Pydantic Svelte open Opus'.split():print(w,to_ipa(w),end=' | ')
    print()
