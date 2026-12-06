# 5. Modal logics and agents

Independent companion for Michael Huth and Mark Ryan, *Logic in Computer Science: Modelling and Reasoning about Systems*, first edition (Cambridge University Press, 2000, ISBN 0521656028). The six-chapter order is corroborated by the [contemporaneous edition review](https://ir.cwi.nl/pub/10761/10761D.pdf); detailed numbering follows the [first-edition index](https://proofwiki.org/wiki/Book%3AMichael_R.A._Huth/Logic_in_Computer_Science%3A_Modelling_and_reasoning_about_systems). Headings, explanations, and examples are original.

## 5.1 Interpreting modes of truth

Necessity, knowledge, and possibility use similar modal operators but different intended relations. A model of knowledge should say which alternatives remain possible for the observer.

## 5.2 Core modal semantics

A Kripke frame gives worlds and edges; a model adds truth assignments. □φ holds when all accessible worlds satisfy φ; ◇φ when some accessible world does.

### 5.2.1 Modal grammar

Add □ to propositional constructors; define ◇φ as ¬□¬φ when using classical Boolean semantics. Annotate operators with agent names when accessibility varies by agent.

### 5.2.2 Accessibility and evaluation

At a world with no outgoing accessibility edges, □φ is vacuous and ◇φ false. If this is inappropriate for the modeled concept, impose seriality or another justified frame condition.

## 5.3 Engineering a modal logic

Choose the intended model class and reason about formulas valid in that class. Adding axioms mechanically without inspecting their frame meaning can encode unjustified agent capabilities.

### 5.3.1 Formulas true everywhere

Validity over a frame class quantifies over valuations and worlds as well as frames. One counterexample frame shows a candidate axiom is not valid for the whole class.

### 5.3.2 Common relation properties

Reflexivity keeps the present world accessible; transitivity preserves reachability through intermediates; Euclideanness relates pairs accessible from one origin. These are independently checkable conditions.

### 5.3.3 Axioms and frame conditions

□p→p corresponds to reflexivity; □p→□□p to transitivity; ◇p→□◇p to Euclideanness. Test candidate correspondence with small counterframes, then prove it generally.

### 5.3.4 Naming axiom systems

K supplies the normal distribution rule; adding T, 4, or 5 changes the admissible frames and interpretations. An epistemic equivalence relation validates the familiar S5-style knowledge principles.

### 5.3.5 Modal entailment

Check premises and conclusion at the same designated world over the stated frame class. Entailment varies when that class changes.

## 5.4 Proving modal facts

Normal necessitation applies to theorems, not arbitrary truths derived using local assumptions. A statement valid under one observed fact at one world need not be known.

## 5.5 Several observers

Different agents can have different equivalence partitions over a common world set. One agent knowing a proposition does not give every other agent that knowledge.

### 5.5.1 Modeling indistinguishability

Two worlds are indistinguishable when an agent has the same modeled observation in both. A hidden input may differ while output and local observation remain identical.

### 5.5.2 Multi-agent KT45

Give each agent its own accessibility relation obeying the intended knowledge properties. Iterated modalities keep order, so K_A K_B p and K_B K_A p need not agree.

### 5.5.3 Deduction with indexed knowledge

Use the rule corresponding to the agent named in the formula. It is invalid to move an argument about A's accessible worlds to B's modal operator without an extra premise.

### 5.5.4 Checking an example

Enumerate worlds, observation classes, and a proposed fact. Evaluate the innermost knowledge operator first if reasoning about what one agent knows about another.

## 5.6 Further reading

Separate observation assumptions from proof rules. If observations become probabilistic or time-dependent, the simple indistinguishability model may no longer answer the intended question.

## Check yourself

Can p and ¬K_A p both hold? Yes, if p is actually true but some A-accessible alternative makes it false.

## Paired lab

Compute single-agent and nested knowledge over different observation classes. These are bounded educational exercises, not proof engines for arbitrary input.

- [Python](../examples/python/05-modal-logics.py)
- [Rust](../examples/rust/05-modal-logics.rs)
