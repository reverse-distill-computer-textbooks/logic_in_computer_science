from itertools import product

def countermodel(premise, goal, variables):
    for row in product((False, True), repeat=variables):
        if premise(*row) and not goal(*row):
            return row
    return None

def implies(a,b): return not a or b
assert countermodel(lambda p,q: p and implies(p,q), lambda p,q:q, 2) is None
assert countermodel(lambda p,q:q, lambda p,q:p, 2) == (False, True)
assert countermodel(lambda p:False, lambda p:p, 1) is None
print("Invalid converse has p=False, q=True; modus ponens has no countermodel.")
