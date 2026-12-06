from itertools import product

def build(order):
    nodes = [None,None]
    unique = {}
    def rec(level, assignment):
        if level == len(order):
            return int(assignment[:2] == assignment[2:])
        var = order[level]
        assignment[var] = 0
        low = rec(level+1, assignment)
        assignment[var] = 1
        high = rec(level+1, assignment)
        if low == high:
            return low
        key = (var,low,high)
        if key not in unique:
            unique[key] = len(nodes)
            nodes.append(key)
        return unique[key]
    root = rec(0,[0]*4)
    return root,nodes

def evaluate(root, nodes, a):
    while root >= 2:
        var, low, high = nodes[root]
        root = high if a[var] else low
    return bool(root)

variants = [build(order) for order in [(0,1,2,3),(0,2,1,3)]]
for a in product((0,1), repeat=4):
    for root,nodes in variants:
        assert evaluate(root,nodes,a) == (a[:2] == a[2:])
sizes = [len(nodes)-2 for _,nodes in variants]
assert sizes == [9,6]
print("Nonterminal nodes (grouped, interleaved):", sizes)
