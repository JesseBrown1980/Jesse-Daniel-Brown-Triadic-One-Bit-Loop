from fractions import Fraction as F
A=-33098475340620903850714094711866586333534207841068266853
B=74273929858001614946523142720259380670718192202825249690957365861172012269056848148
# ICARM curve 9018, first three published witnesses.
points=[
(F("116792334325311383395701082197487881/27962944"),F("-13944341026230399359123632150584776455365617480823175/147868047872")),
(F(2052829883846100911609946549),F(122389716083401034283084306105805993310350)),
(F(-161805895787641473967056588),F(282179414638285398590673844594605609294907))]
for x,y in points:
    assert y*y+x*y+y==x*x*x+A*x+B
b2=1
b4=2*A+1
b6=4*B+1
b8=B-A-A*A
D=-b2*b2*b8-8*b4**3-27*b6**2+9*b2*b4*b6
assert D!=0
for p in (11,13,17,23,37,41,43,47,53,59,61,67,71,73,79,83,89,101):
    if D%p==0: continue
    count=1+sum((y*y+x*y+y-x*x*x-A*x-B)%p==0 for x in range(p) for y in range(p))
    trace=p+1-count
    assert trace*trace<=4*p
    for x,y in points:
        if x.denominator%p==0 or y.denominator%p==0: continue
        u=x.numerator*pow(x.denominator,-1,p)%p
        v=y.numerator*pow(y.denominator,-1,p)%p
        assert (v*v+u*v+v-u*u*u-A*u-B)%p==0
    print(p,count,trace)
print("9018 membership and good reduction controls PASS")
