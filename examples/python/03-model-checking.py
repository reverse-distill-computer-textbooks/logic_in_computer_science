edges = ((1,2),(1,),(3,),(3,))
states = set(range(len(edges)))

def pre(candidate, universal=False):
    quantifier = all if universal else any
    return {s for s, nexts in enumerate(edges) if quantifier(t in candidate for t in nexts)}

def fixed(seed, step):
    while True:
        after = step(seed)
        if after == seed:
            return seed
        seed = after

grant = {3}
ef = fixed(set(), lambda x: grant | pre(x))
af = fixed(set(), lambda x: grant | pre(x, universal=True))
eg = fixed(states, lambda x: (states-grant) & pre(x))
assert ef == {0,2,3} and af == {2,3} and eg == {0,1}
assert eg == states-af
print("Grant is possible but not inevitable from state 0.")
