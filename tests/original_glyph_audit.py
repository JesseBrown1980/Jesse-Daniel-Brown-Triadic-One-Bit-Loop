"""Integer-only independent source audit; original transductive glyph IDs."""
import base64
import hashlib
import struct
from pathlib import Path
from collections import Counter

raw = base64.b64decode((Path(__file__).resolve().parents[1] / "fixtures/mythos-blue.gguf.b64").read_text())
assert len(raw) == 50752
assert hashlib.sha256(raw).hexdigest() == "3dd92a42160a38c121980957ce9eabbea216678892801d7ea3ed4e99e96c3aae"
labels = []
offset = 0
for c, size in enumerate((6, 6, 15)):
    words = struct.unpack_from("<4096I", raw, 832 + c * 16384)
    vocab = sorted(set(words))
    assert len(vocab) == size
    mapping = {w: offset + i for i, w in enumerate(vocab)}
    labels.append([mapping[w] for w in words])
    offset += size
assert offset == 27

def trits(x):
    return (x % 3, x // 3 % 3, x // 9)

def delta(a, b):
    return tuple((y-x) % 3 for x,y in zip(trits(a), trits(b)))

def inv(v):
    return tuple(-x % 3 for x in v)

tiles = sorted(range(64), key=lambda i: hashlib.sha256(
    ("MYTHOS-GLYPH27-TILE-20261112-%d" % i).encode()).digest())
def pairs(ids):
    for t in ids:
        by,bx = divmod(t,8)
        for channel in labels:
            for y in range(by*8,by*8+8):
                for x in range(bx*8,bx*8+7):
                    i=y*64+x
                    yield channel[i],channel[i+1]

train = list(pairs(tiles[:40]))
zero = (0,0,0)
counts = Counter(min(d,inv(d)) for a,b in train if (d:=delta(a,b)) != zero)
v = min(counts, key=lambda d: (-counts[d],d))
print("DIRECTION",v)
for name, ids in (("train",tiles[:40]),("validation",tiles[40:52]),("test",tiles[52:])):
    census = Counter()
    bits = 0
    for a,b in pairs(ids):
        d=delta(a,b)
        if d==zero:
            tag,cost="stay",1
        elif d==v:
            tag,cost="forward",3
        elif d==inv(v):
            tag,cost="reverse",3
        else:
            tag,cost="exception",7
        census[tag]+=1
        bits+=cost
    n=sum(census.values())
    assert n==len(ids)*168
    # Prefix code: stay=0, forward=100, reverse=101, exception=11+5-bit target.
    # Charge 5 bits for direction and 5 bits per independent row start.
    total=bits+5+len(ids)*24*5
    print(name,dict(census),"bits_with_row_starts_and_direction",total,"fixed5",len(ids)*192*5)
