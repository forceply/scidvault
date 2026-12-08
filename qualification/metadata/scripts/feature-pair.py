"""Paired measurements with identical consumer source and different feature sets."""
import argparse, json, random, statistics, subprocess, hashlib
from pathlib import Path
p=argparse.ArgumentParser()
p.add_argument('fixture',type=Path)
p.add_argument('bins',type=Path)
p.add_argument('report',type=Path)
a=p.parse_args()
rng=random.Random(0x8c4e)
arms={'A':'reference','A2':'reference','B':'minimal'}
rows={k:[] for k in arms}
fingerprint=None
for i in range(-1,30):
    order=list(arms);rng.shuffle(order)
    for arm in order:
        d=json.loads(subprocess.check_output([a.bins/arms[arm],a.fixture],text=True))
        signature=(d['records'],d['matches'],d['iterations_per_sample'],tuple(sorted((r['round'],r['mode'],r['result_checksum']) for r in d['samples'])))
        if fingerprint is None: fingerprint=signature
        assert signature==fingerprint
        assert all(r['allocations']==0 and r['allocation_bytes']==0 for r in d['samples'])
        if i>=0: rows[arm].append(d)
stats={}
for mode in ['native-decoded','native-raw','typed-view']:
    def samples(arm):
        return [statistics.median(r['ns'] for r in d['samples'] if r['mode']==mode)/d['iterations_per_sample'] for d in rows[arm]]
    base=samples('A')
    stats[mode]={}
    for arm in arms:
        x=samples(arm)
        ratios=[b/a for a,b in zip(base,x)]
        boot=sorted(statistics.median(rng.choices(ratios,k=len(ratios))) for _ in range(3000))
        stats[mode][arm]={'median_ns':statistics.median(x),'ratio':statistics.median(ratios),'ci95':[boot[75],boot[2925]]}
report={'records':fingerprint[0],'matches':fingerprint[1],'pairs':30,'fixture_sha256':hashlib.sha256(a.fixture.read_bytes()).hexdigest(),'namebase_sha256':hashlib.sha256(a.fixture.with_suffix('.sn4').read_bytes()).hexdigest(),'binaries':{k:{'bytes':(a.bins/k).stat().st_size,'sha256':hashlib.sha256((a.bins/k).read_bytes()).hexdigest()} for k in set(arms.values())},'stats':stats,'raw':rows}
a.report.write_text(json.dumps(report,indent=2)+'\n')
print(json.dumps({k:v for k,v in report.items() if k!='raw'},indent=2))
