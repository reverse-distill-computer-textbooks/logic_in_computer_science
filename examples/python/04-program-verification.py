def sum_by_loop(n):
    assert n >= 0
    i = total = 0
    assert total == i*(i-1)//2
    while i < n:
        old_rank = n-i
        total += i
        i += 1
        assert 0 <= i <= n and total == i*(i-1)//2
        assert 0 <= n-i < old_rank
    assert i == n and total == n*(n-1)//2
    return total

for n in range(65):
    assert sum_by_loop(n) == sum(range(n))
print("Invariant and ranking assertions passed on inputs 0..64.")
