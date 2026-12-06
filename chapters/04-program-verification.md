# 4. Program verification

Independent companion for Michael Huth and Mark Ryan, *Logic in Computer Science: Modelling and Reasoning about Systems*, first edition (Cambridge University Press, 2000, ISBN 0521656028). The six-chapter order is corroborated by the [contemporaneous edition review](https://ir.cwi.nl/pub/10761/10761D.pdf); detailed numbering follows the [first-edition index](https://proofwiki.org/wiki/Book%3AMichael_R.A._Huth/Logic_in_Computer_Science%3A_Modelling_and_reasoning_about_systems). Headings, explanations, and examples are original.

## 4.1 Why make intent explicit?

A proof about code only establishes the stated contract. Specify edge conditions and exceptional behavior before trying to prove an appealing but incorrect postcondition.

## 4.2 A small imperative setting

Use assignments, sequencing, branching, and loops to make verification obligations structural. Separate the program state from the external logic describing it.

### 4.2.1 Core statements

Assignment updates one variable, sequence composes state changes, and a loop examines its guard each iteration. Define arithmetic semantics before proving identities about overflows.

### 4.2.2 Hoare triples

{P} C {Q} says executions beginning in P end in Q if they terminate for partial correctness. Do not swap the old and new uses of a program variable.

### 4.2.3 Partial and total guarantees

Partial correctness can hold for a nonterminating program. Total correctness includes termination on every permitted input; infinite loops cannot satisfy that stronger reading.

### 4.2.4 Logical names are not storage

Introduce a logical constant n₀ to remember the initial value of mutable n. Assignments update n, not n₀; invariants compare the two.

## 4.3 Partial-correctness calculus

For loops prove invariant initiation, preservation under the guard, and implication of the postcondition when the guard is false.

### 4.3.1 Assignment and composition

For x:=e and postcondition Q, substitute e capture-avoidantly for x in Q to get a precondition. For sequence, choose an intermediate assertion shared by adjacent triples.

### 4.3.2 Proof tableaux

Annotate program points with assertions, then derive one proof obligation per local step. Leave quantified facts in the assertions when finite testing cannot cover them.

### 4.3.3 Reasoning about a minimum-sum segment

Track the least sum among segments ending at the current index separately from the least over all positions seen; if empty segments are allowed that changes the initial/neutral value. This distinction yields a local invariant for the scan.

## 4.4 Total correctness and ranking

Take a natural-valued measure that strictly decreases on each loop iteration while guarded. A bounded quantity that sometimes increases does not, on its own, prove termination.

## 4.5 Further reading

Try verifying the same loop with mathematical integers and with finite machine arithmetic. Decide whether to prove no overflow or specify wrapping behavior.

## Check yourself

Can a passing set of bounded invariant checks prove termination for all n? No; a general well-founded ranking proof is separate.

## Paired lab

Check accumulation initiation, preservation, exit, and a strictly decreasing variant on bounded inputs. These are bounded educational exercises, not proof engines for arbitrary input.

- [Python](../examples/python/04-program-verification.py)
- [Rust](../examples/rust/04-program-verification.rs)
