# 6. Binary decision diagrams

Independent companion for Michael Huth and Mark Ryan, *Logic in Computer Science: Modelling and Reasoning about Systems*, first edition (Cambridge University Press, 2000, ISBN 0521656028). The six-chapter order is corroborated by the [contemporaneous edition review](https://ir.cwi.nl/pub/10761/10761D.pdf); detailed numbering follows the [first-edition index](https://proofwiki.org/wiki/Book%3AMichael_R.A._Huth/Logic_in_Computer_Science%3A_Modelling_and_reasoning_about_systems). Headings, explanations, and examples are original.

## 6.1 Choosing a Boolean representation

A truth table costs 2^n entries and a formula may repeat the same subproblem. A BDD shares equivalent suffix computations through a DAG; its size depends on order.

### 6.1.1 Tables and syntax

Truth tables give extensional semantics; formula trees give compositional syntax. Generate both for small cases to check that equivalent implementations produce the same mapping.

### 6.1.2 Decision nodes

A node tests one variable and follows a low or high edge. Leaves are 0 and 1; applying an input visits one path, not the entire diagram.

### 6.1.3 Fixed variable order

Require the same relative variable order along every root-to-leaf path, even when a path skips variables. With reduction under a fixed order, equal functions have equivalent canonical graph structure.

## 6.2 Operating on reduced diagrams

Use a unique table to intern identical nodes and a computed table to memoize operations. Node handles can be compared for equivalence only within a compatible manager and order.

### 6.2.1 Reducing a graph

Merge nodes whose tested variable and both children match, and remove a test when both children are equal. Reduce bottom-up so equivalent children already share a canonical identity.

### 6.2.2 Combining diagrams

Apply a Boolean operator by selecting the earliest next variable and recursing for both values, skipping split on a diagram that does not test that variable yet. Memoize operand pairs.

### 6.2.3 Restriction

Substitute x=0 or x=1 by selecting the proper outgoing edge where x is tested, preserving other nodes and reducing identical children.

### 6.2.4 Existential abstraction

∃x.f equals f[x:=0]∨f[x:=1]; universal abstraction uses ∧. In symbolic verification this eliminates variables that are witnesses rather than part of the resulting set.

### 6.2.5 Practical bounds

Variable order can change graph size exponentially. Record manager order and benchmark construction and intermediate nodes, not just final node count.

## 6.3 Symbolic model checking

Encode subsets as characteristic functions and transitions as relations on current and next variables. Manipulating sets symbolically can avoid explicit enumeration but is not guaranteed smaller.

### 6.3.1 Characteristic functions

A Boolean state encoding makes each bit pattern one possible state. Exclude invalid encodings explicitly so complements and quantification use the intended universe.

### 6.3.2 Encoding a relation

R(s,t) is true for legal next pairs; current and next state bits need distinct names and consistent variable order. A next-state equation may be represented relationally even when update is deterministic.

### 6.3.3 Predecessor operations

Pre∃(U)(s)=∃t.(R(s,t)∧U(t)). For universal successors use ¬Pre∃(¬U), accounting for any deadlock/totality assumptions.

### 6.3.4 Building BDDs in practice

Construct transition partitions and quantify variables when no longer needed. Interleaving corresponding current/next bits often helps simple equality constraints; validate rather than assuming universal benefit.

## 6.4 A relational fixed-point language

The modal μ-calculus makes least and greatest fixed points explicit. Its variables stand for sets, and positivity conditions enforce the monotone maps needed for fixed-point semantics.

### 6.4.1 Reading syntax and meaning

μX.F(X) is a least fixed point, νX.F(X) greatest. Over a finite system start iteration at ∅ or all states respectively, using the type of variables and meaning of relational operators to interpret F.

### 6.4.2 Recasting CTL

Reachability EF p translates as μX.(p∨EX X). Infinite maintenance EG p translates as νX.(p∧EX X). Symbolic encodings implement the same set iterations as explicit-state algorithms.

## 6.5 Further reading

Compare all paths of a small truth table to BDD evaluation, then test two orders on the same comparator and report intermediate sizes as well as the final diagram.

## Check yourself

Why do BDD identity tests require the same variable order? Reduction is canonical per fixed order, not across arbitrary orderings.

## Paired lab

Construct and evaluate a reduced ordered decision diagram with a unique table, and compare two orders. These are bounded educational exercises, not proof engines for arbitrary input.

- [Python](../examples/python/06-bdds.py)
- [Rust](../examples/rust/06-bdds.rs)
