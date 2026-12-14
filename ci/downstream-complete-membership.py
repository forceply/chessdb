#!/usr/bin/env python3
import argparse,pathlib,subprocess,json,hashlib,struct
p=argparse.ArgumentParser()
for k in ('a','a2','b','root','out'):p.add_argument('--'+k,required=True)
a=p.parse_args();out=pathlib.Path(a.out);root=pathlib.Path(a.root)
out.mkdir(exist_ok=True)
def run(k,mode,name,case):return json.loads(subprocess.check_output([getattr(a,k),mode,str(root/name),case,'audit'],text=True))
def digest(ids):return hashlib.sha256(b''.join(struct.pack('<Q',i) for i in ids)).hexdigest()
summary=[]
for case in ('all','root','e4','sicilian','boolean','rated','material','fragment','mirror'):
 baseline=None
 for mode,name in [('compact','compact.pb'),('reference','reference.pb'),('scid','corpus.si5'),('scid-certified','corpus.si5')]:
  rows={}
  for k in ('a','a2','b'):
   r=run(k,mode,name,case)
   ids=r['complete_ids']
   assert len(ids)==r['signature'][0]
   path=out/f'{case}-{mode}-{k}.json'
   path.write_text(json.dumps(r,separators=(',',':'))+'\n')
   rows[k]=r
  assert rows['a']['complete_ids']==rows['a2']['complete_ids']==rows['b']['complete_ids'],(case,mode,'full ID parity')
  assert rows['a']['signature']==rows['a2']['signature']==rows['b']['signature'],(case,mode,'first page parity')
  assert rows['a']['audit']==rows['a2']['audit']==rows['b']['audit'],(case,mode,'witness/resume parity')
  ids=rows['b']['complete_ids']
  if baseline is None:baseline=ids
  res=dict(case=case,mode=mode,count=len(ids),digest=digest(ids),full_ordered_parity=True,cross_driver_ordered_parity=baseline==ids)
  summary.append(res);print(json.dumps(res),flush=True)
  (out/'summary.json').write_text(json.dumps(summary,indent=2)+'\n')
