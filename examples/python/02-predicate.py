def forall_exists(domain, r):
    return all(any(r(x,y) for y in domain) for x in domain)

def exists_forall(domain, r):
    return any(all(r(x,y) for x in domain) for y in domain)

different = lambda x,y:x!=y
assert forall_exists([0,1], different)
assert not exists_forall([0,1], different)
assert not forall_exists([0], different)
assert exists_forall([0,1], lambda x,y:y==0)
print("Pointwise witnesses exist, but no one witness works for all objects.")
