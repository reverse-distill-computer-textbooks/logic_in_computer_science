from itertools import product
worlds = list(product((False,True), repeat=2))

def knows(agent, world, prop):
    return all(prop(other) for other in worlds if other[agent] == world[agent])

p = lambda w:w[0]
w = (True,False)
assert p(w) and knows(0,w,p) and not knows(1,w,p)
assert not knows(1,w,lambda v:knows(0,v,p))
assert knows(1,w,lambda v:knows(0,v,p) == p(v))
print("B knows A can tell whether p, but does not know that A knows p.")
