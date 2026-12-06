# 3. Verification by model checking

Independent companion for Michael Huth and Mark Ryan, *Logic in Computer Science: Modelling and Reasoning about Systems*, first edition (Cambridge University Press, 2000, ISBN 0521656028). The six-chapter order is corroborated by the [contemporaneous edition review](https://ir.cwi.nl/pub/10761/10761D.pdf); detailed numbering follows the [first-edition index](https://proofwiki.org/wiki/Book%3AMichael_R.A._Huth/Logic_in_Computer_Science%3A_Modelling_and_reasoning_about_systems). Headings, explanations, and examples are original.

## 3.1 Why enumerate behaviors?

Testing individual runs can miss an interleaving. A finite transition model can expose a counterexample among all modeled runs, but modeling omissions are still omissions.

## 3.2 CTL grammar

Every temporal operator in CTL combines immediately with a path quantifier, A or E. EX p asks for at least one immediate successor satisfying p; AF p says every path eventually encounters p.

## 3.3 Satisfaction on transition systems

A Kripke structure labels states with atoms and has transitions. State formulas are evaluated at a state, path operators along chosen paths. Add a self-loop at a deadlock only if the intended infinite-path semantics models that stutter.

### 3.3.1 Specification patterns

AG safe expresses an invariant; AG(req→AF grant) an all-path response obligation. EF fail asks if failure is reachable, not whether it is inevitable.

### 3.3.2 Rewriting temporal formulas

¬EF bad equals AG ¬bad; strong until requires the right operand to happen, so it cannot be replaced by weak until without changing liveness.

## 3.4 Two-agent mutual exclusion

Model request, critical, and idle states from a shared resource example. Safety forbids both agents critical; progress additionally says that an eligible requester eventually enters, under stated assumptions.

### 3.4.1 Starting with a minimal model

Build the simplest transition relation and search for simultaneous entry. Example: if both observe an available resource before either claims it, non-atomic observation and claiming matters to the state graph.

### 3.4.2 Revising the model

Represent ownership or intermediate protocol states explicitly. Check that correction of the safety rule has not introduced starvation or deadlock by removing legal progress paths.

## 3.5 Labeling states algorithmically

Compute a satisfying-state set per subformula, bottom-up. The root label identifies every possible starting state that satisfies the specification.

### 3.5.1 Reachability-based labels

EX uses predecessors and EU grows backward from states satisfying its goal through permitted states. EG can use SCCs or a greatest fixed point sustaining an infinite path.

### 3.5.2 Evaluator structure

Evaluate atoms, then set complement/intersection and the chosen temporal operators. Cache by subformula; an efficient work-list reachability pass processes edges instead of resweeping all states at every round.

### 3.5.3 State explosion

n Boolean variables can denote 2^n states before any transitions are analyzed. Simplify irrelevant dimensions, exploit symmetry where warranted, or use symbolic representations, but test preservation of chosen properties.

## 3.6 The first edition's SMV approach

Use declarative state definitions, next-state relations, and CTL specs. Keep this edition's SMV discussion distinct from the second edition's NuSMV organization; the local lab needs neither.

### 3.6.1 Declaring modules

Modules group state and transitions with explicit parameters. Decide whether two different components share a variable or see separate instances.

### 3.6.2 Composition semantics

Synchronous composition updates components together under the same logical step. Interleaving advances selected components; it requires stating how the scheduler behaves, including fairness if relevant.

### 3.6.3 Checking exclusion again

Check both reachability of a critical section and exclusion of simultaneous entry. If no request is ever possible, an invariant can pass vacuously.

### 3.6.4 Alternating-bit acknowledgements

A sender toggles a one-bit sequence after a matching acknowledgment; a receiver distinguishes the current delivery from a preceding duplicate. Put loss, duplication, and eventual-delivery assumptions in the model explicitly rather than hiding them in a link stub.

## 3.7 Fairness filters

Fairness excludes paths the specification should not quantify over, such as indefinite neglect by a fair scheduler. It is an environmental hypothesis, not a proven property unless separately established.

## 3.8 Nearby temporal logics

CTL questions branch from states; LTL describes linear traces, and CTL* nests state and path conditions more freely. Choose by the intended quantifier structure, not syntactic convenience.

### 3.8.1 Linear traces

X asks about the next position, F about some future position including now, and G about all positions. LTL model satisfaction commonly means all designated traces satisfy the path formula.

### 3.8.2 Mixing branches and paths

CTL* can quantify over paths containing compound temporal properties, such as E(F p∧G q). Checking two existential formulas separately does not force the same witness path.

### 3.8.3 Expressiveness

Some properties require a branching view, others a trace view. Compare languages via semantic translations or countermodels, not by equating similarly named operators.

## 3.9 Fixed points for CTL

On a finite power-set lattice, iteration from ∅ finds the least fixed point of a monotone function; iteration from the full state set finds the greatest.

### 3.9.1 Monotone maps

If U⊆V, a predecessor operator is monotone when Pre(U)⊆Pre(V). Complement reverses inclusion, so unrestricted negation of a fixed-point variable can break the required premise.

### 3.9.2 Why EG works

Iterate X←Sφ∩Pre∃(X) from all states. Eliminate any state unable to stay inside the candidate set; remaining states have a successor chain contained in Sφ.

### 3.9.3 Why EU works

Iterate X←Sψ∪(Sφ∩Pre∃(X)) from ∅. Iteration k adds precisely states with appropriately bounded witness paths; convergence is all such finite-prefix witnesses.

## 3.10 Further reading

Trace one EU and one EG computation by hand; report model size and treatment of deadlocks/fairness before comparing tools.

## Check yourself

Can EF grant be true while AF grant is false? Yes: one branch grants, while another can postpone forever.

## Paired lab

Compute EF, AF, and EG on a four-state model with least/greatest fixed points. These are bounded educational exercises, not proof engines for arbitrary input.

- [Python](../examples/python/03-model-checking.py)
- [Rust](../examples/rust/03-model-checking.rs)
