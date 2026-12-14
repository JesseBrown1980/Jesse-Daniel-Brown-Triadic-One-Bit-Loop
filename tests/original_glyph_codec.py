"""Reference packet: fixed tile geometry, explicit vocabulary, exact slice replay."""
from original_glyph_audit import raw, labels, tiles, v, inv, delta, trits
import struct
import hashlib

def glyph(t):
    return t[0]+3*t[1]+9*t[2]

def rows(ids):
    for t in ids:
        by,bx=divmod(t,8)
        for ch in labels:
            for y in range(by*8,by*8+8):
                yield ch[y*64+bx*8:y*64+bx*8+8]

def encode(rs, direction):
    bits=f"{glyph(direction):05b}"
    for row in rs:
        bits+=f"{row[0]:05b}"
        for a,b in zip(row,row[1:]):
            d=delta(a,b)
            bits+=("0" if a==b else "100" if d==direction else
                   "101" if d==inv(direction) else "11"+f"{b:05b}")
    payload=int(bits.ljust((len(bits)+7)//8*8,"0"),2).to_bytes((len(bits)+7)//8,"big")
    body=struct.pack(">I",len(bits))+payload
    return body+hashlib.sha256(body).digest()

def decode(packet,nrows):
    if len(packet)<37 or hashlib.sha256(packet[:-32]).digest()!=packet[-32:]:
        raise ValueError("digest")
    n=struct.unpack_from(">I",packet)[0]
    payload=packet[4:-32]
    if len(payload)!=(n+7)//8:
        raise ValueError("length")
    bits="".join(f"{x:08b}" for x in payload)
    if "1" in bits[n:]:
        raise ValueError("padding")
    pos=0
    def take(k):
        nonlocal pos
        if pos+k>n:
            raise ValueError("truncated")
        x=int(bits[pos:pos+k],2)
        pos+=k
        return x
    direction=take(5)
    if not 0<direction<27:
        raise ValueError("direction")
    d=trits(direction)
    out=[]
    for _ in range(nrows):
        a=take(5)
        if a>=27:
            raise ValueError("glyph")
        row=[a]
        for _ in range(7):
            if take(1):
                if take(1):
                    a=take(5)
                else:
                    sign=-1 if take(1) else 1
                    a=glyph(tuple((x+sign*y)%3 for x,y in zip(trits(a),d)))
            if a>=27:
                raise ValueError("glyph")
            row.append(a)
        out.append(row)
    if pos!=n:
        raise ValueError("trailing bits")
    return out

vocab=[]
for c in range(3):
    vocab.extend(sorted(set(struct.unpack_from("<4096I",raw,832+c*16384))))
table=struct.pack("<27I",*vocab)
for name,ids in (("train",tiles[:40]),("validation",tiles[40:52]),("test",tiles[52:]),("all",tiles)):
    rs=list(rows(ids))
    packet=encode(rs,v)
    restored=decode(packet,len(rs))
    assert restored==rs
    # Fixed channel order and source row geometry are shared by this format.
    for i,row in enumerate(restored):
        t=ids[i//24]
        c=(i%24)//8
        y=t//8*8+i%8
        x=t%8*8
        original=struct.unpack_from("<8I",raw,832+c*16384+4*(y*64+x))
        assert tuple(vocab[g] for g in row)==original
    for i in (0,len(packet)//2,len(packet)-1):
        bad=bytearray(packet)
        bad[i]^=1
        try:
            decode(bad,len(rs))
        except ValueError:
            pass
        else:
            raise AssertionError("corruption accepted")
    print("PACKET",name,"glyphs",len(rs)*8,"bytes",len(packet),"with_vocab",len(packet)+len(table),"fixed5_with_vocab",len(rs)*5+len(table))
