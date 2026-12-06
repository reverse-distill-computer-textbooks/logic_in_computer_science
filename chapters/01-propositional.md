# 1. Propositional logic

Independent companion for Michael Huth and Mark Ryan, *Logic in Computer Science: Modelling and Reasoning about Systems*, first edition (Cambridge University Press, 2000, ISBN 0521656028). The six-chapter order is corroborated by the [contemporaneous edition review](https://ir.cwi.nl/pub/10761/10761D.pdf); detailed numbering follows the [first-edition index](https://proofwiki.org/wiki/Book%3AMichael_R.A._Huth/Logic_in_Computer_Science%3A_Modelling_and_reasoning_about_systems). Headings, explanations, and examples are original.

## 1.1 Statements with truth values

Fix a vocabulary of atoms, then distinguish an assertion from requests, questions, and commands. Model “if reset is active, the register is empty” as an implication; it does not assert reset is active or say what caused the register state.

## 1.2 Deriving conclusions

A sequent Γ⊢φ states syntactic derivability. Parenthesized scopes keep temporary hypotheses local; a conclusion within one assumption block cannot be copied outside unless a rule discharges that assumption.

### 1.2.1 Primitive proof steps

An introduction constructs a connective; elimination uses one already established. From p and p→q, infer q. To prove p→q, assume p, derive q, and discharge p.

### 1.2.2 Reusable derived steps

A derived rule is shorthand for a legal derivation. Derive modus tollens by assuming p, combining it with p→q and ¬q, and obtaining a contradiction.

### 1.2.3 Organizing a proof

Work backward from the goal's outer connective and forward from available premises. For ∨ elimination, prove the same conclusion in both cases, not merely in the more convenient one.

### 1.2.4 Two directions of provability

φ and ψ are provably equivalent when each is derivable from the other. A one-way implication may suffice for a design invariant; do not infer the converse unless proved.

### 1.2.5 Contradiction as a tool

To show an assumption is impossible, derive ⊥ under it. Classical proof by contradiction can also discharge ¬φ to infer φ; state when the reasoning depends on a classical rule.

## 1.3 Grammar of formulas

An abstract syntax tree distinguishes p∧(q∨r) from (p∧q)∨r independently of display. Recursion over grammatical constructors is the basis for evaluators, transformations, and structural proof.

## 1.4 Truth under assignments

A valuation assigns Booleans to all atoms. Γ⊨φ means every valuation satisfying Γ satisfies φ, so one violating valuation defeats entailment.

### 1.4.1 Connectives as functions

Disjunction here is inclusive. Material implication is false only when antecedent is true and consequent false; no causal or temporal relation is implied.

### 1.4.2 Induction for recursive syntax

To prove a property of all formulas, prove it for atoms and show each constructor preserves it under induction hypotheses for immediate subformulas. Induction on variables would not cover arbitrary nesting.

### 1.4.3 Why proofs preserve truth

Verify each rule preserves semantic entailment under discharged assumptions, then induct over the derivation. Soundness forbids a proof of an invalid sequent.

### 1.4.4 Why valid statements are provable

For classical propositional deduction, completeness yields derivability from semantic entailment. A truth-table argument has to turn all rows into proof obligations and then discharge cases; it does not promise short proofs.

## 1.5 Useful normal forms

Normal forms make some tasks mechanical, such as deciding if a conjunction of clauses can be satisfied. Distinguish rewriting that preserves equivalence from encoding that only preserves satisfiability.

### 1.5.1 Separating three semantic questions

Equivalence asks for matching truth values under all shared valuations, satisfiability asks for any true valuation, and validity asks for every valuation. φ valid iff ¬φ unsatisfiable.

### 1.5.2 Clausal representation

A CNF formula is a conjunction of disjunctions of literals. Repeated distribution can grow exponentially; a solver-oriented encoding can instead introduce auxiliary variables and preserve satisfiability.

### 1.5.3 Horn restrictions

A Horn clause has at most one positive literal; read a single positive literal as a rule head, and no positive literals as a forbidden conjunction. Forward closure of facts detects a violated negative clause in this fragment.

## 1.6 Further reading

Contrast proof search, truth-table enumeration, and SAT solving; each answers a different operational question. When using modern SAT, record whether the property was encoded as failure or as satisfaction.

## Check yourself

How can a verifier use SAT to test Γ⊨φ? Ask whether conjunction(Γ)∧¬φ is satisfiable; a satisfying assignment is a counterexample.

## Paired lab

Enumerate propositional countermodels and show the difference between entailment and converse. These are bounded educational exercises, not proof engines for arbitrary input.

- [Python](../examples/python/01-propositional.py)
- [Rust](../examples/rust/01-propositional.rs)
