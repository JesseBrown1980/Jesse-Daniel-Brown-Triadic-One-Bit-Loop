from itertools import product
n=0
for s in range(3):
    for k in range(13):
        seen=set()
        for bits in product(range(2),repeat=k):
            x=s; path=[x]
            for b in bits:
                y=(x+2*b-1)%3
                assert y!=x and (y-2*b+1)%3==x
                x=y; path.append(x)
            assert tuple(path) not in seen
            seen.add(tuple(path)); n+=1
            assert tuple(int((b-a)%3==1) for a,b in zip(path,path[1:]))==bits
assert n==24573
print(n,'paths PASS')
