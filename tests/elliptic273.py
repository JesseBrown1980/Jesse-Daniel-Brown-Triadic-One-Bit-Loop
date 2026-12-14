from fractions import Fraction as F
A=-201769035260418549083594900060734240952308696994802735114305555
B=1151107939141058565733479426024323225135665982951300586808823640527729578307228357301072889377
P=(F(-4761204159891138283979053265906),F(44764265461782973805868732003346421827415264953))
Q=(F(-14158422539541566469588779426546),F(34199834254251713784176619895082644508395077433))
R=(F(-11522667358396562420423130332066),F(-44115070023357103726405378140637465204943359607))
def valid(p):
    if p is None: return True
    x,y=p
    return y*y+x*y==x*x*x+A*x+B
def neg(p):
    if p is None: return None
    x,y=p
    return x,-y-x
def add(p,q):
    if p is None: return q
    if q is None: return p
    if p==neg(q): return None
    x,y=p
    u,v=q
    m=(3*x*x+A-y)/(2*y+x) if p==q else (v-y)/(u-x)
    b=y-m*x
    z=m*m+m-x-u
    return z,-(m+1)*z-b
assert all(map(valid,(P,Q,R)))
for p in (P,Q,R):
    assert add(p,neg(p)) is None
    assert add(add(p,p),p) is not None
    for q in (P,Q,R):
        s=add(p,q)
        assert valid(s)
        assert add(s,neg(q))==p
        assert s==add(q,p)
        for r in (P,Q,R):
            assert add(add(p,q),r)==add(p,add(q,r))
print("curve273: three source witnesses, nine pair checks, 27 associativity checks")
