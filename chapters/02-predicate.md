# 2. Predicate logic

Independent companion for Michael Huth and Mark Ryan, *Logic in Computer Science: Modelling and Reasoning about Systems*, first edition (Cambridge University Press, 2000, ISBN 0521656028). The six-chapter order is corroborated by the [contemporaneous edition review](https://ir.cwi.nl/pub/10761/10761D.pdf); detailed numbering follows the [first-edition index](https://proofwiki.org/wiki/Book%3AMichael_R.A._Huth/Logic_in_Computer_Science%3A_Modelling_and_reasoning_about_systems). Headings, explanations, and examples are original.

## 2.1 Going beyond atoms

Propositions hide common structure across objects. “Every active device has an address” becomes ∀x.(Active(x)→Addressed(x)), making the intended inference apply to a newly introduced device.

## 2.2 Syntax and binding

Keep symbols' arities fixed. Unlike a propositional evaluator, a first-order evaluator takes both a structure interpreting symbols and an environment for free variables.

### 2.2.1 Terms denote objects

Variables, constants, and applications of functions compose terms. A term such as next(x) is not true or false; Insert terms as predicate arguments to form atomic formulas.

### 2.2.2 Boolean-valued formulas

Predicates apply to tuples of terms; Boolean operators and quantifiers form larger formulas. Parenthesize quantifier scope: ∀x.(P(x)∨Q(x)) does not distribute over ∨.

### 2.2.3 Free and quantified occurrences

The same variable name can be free in one subexpression and bound in another. Renaming a bound variable preserves meaning only if it avoids capturing existing free occurrences.

### 2.2.4 Capture-avoiding substitution

When substituting free y for x in ∀y.R(x,y), rename the binder first, yielding ∀z.R(y,z). Naively writing ∀y.R(y,y) changes what the predicate asserts.

## 2.3 Rules for reasoning about quantifiers

Make fresh-name requirements explicit; assumptions about a selected witness are not general truths about all objects.

### 2.3.1 Natural deduction at quantifiers

∀ elimination instantiates a free-for term. ∀ introduction requires an arbitrary parameter independent of open assumptions. Existential elimination chooses a fresh witness locally and prevents it leaking into the final conclusion.

### 2.3.2 Equivalences and restrictions

¬∀x.P(x) is equivalent to ∃x.¬P(x) classically. Exchanging ∀ and ∃ in ∀x∃y.R(x,y) normally changes the property to a single shared witness.

## 2.4 Interpreting first-order formulas

Predicates denote relations over a domain, functions denote total maps in ordinary first-order semantics, and quantifiers range over domain values. Quantified variables are actual witnesses in the model, not just names available in source.

### 2.4.1 Models and variable assignments

For domain {0,1}, interpret R(x,y) as x≠y. Each x has a related y, but no single y works for both x values; evaluating both quantifier orders checks the distinction.

### 2.4.2 Entailment across structures

To refute validity, find one structure and free-variable assignment where the formula fails. Running model checks over selected finite domains is useful but does not establish unrestricted first-order validity.

### 2.4.3 Equality and identity

Logical equality denotes identity on the domain. Two constants need not denote different objects unless the theory imposes that constraint; treating source names as distinct is an additional modeling convention.

## 2.5 No universal decision procedure

First-order validity is not decidable in general. A proof search can semidecide validity under a complete proof system but may run forever on invalid inputs. Restrict the fragment, domain, or inference goal when automation needs termination.

## 2.6 Further reading

Try a finite model checker and a first-order prover on the same formulas. Explain why a single countermodel is decisive while any bounded search ending without one is limited evidence.

## Check yourself

Does each job having some owner imply one person owns every job? No; ∀job∃person differs from ∃person∀job.

## Paired lab

Evaluate both quantifier orders over finite structures and reproduce a countermodel. These are bounded educational exercises, not proof engines for arbitrary input.

- [Python](../examples/python/02-predicate.py)
- [Rust](../examples/rust/02-predicate.rs)
